//! The pieces of a script, one after the other.

use super::super::models::{BlockKind, Condition, Effect, ObjectId};
use super::player::{Cue, Happened, MOST_STEPS, Player};
use super::script_run::{Run, Step};

impl Player {
    /// How many states come after the one that is seen. From the last one, all
    /// of them, because it begins again.
    fn states_left(&self, target: ObjectId) -> u16 {
        let group = self.diagram.group_of(target);
        let states = self.diagram.states(&group);
        let now = self.diagram.state_now(&group).id;
        let after = states.iter().filter(|state| state.id > now).count();
        let left = if after == 0 && states.len() > 1 { states.len() } else { after };
        u16::try_from(left).unwrap_or(BlockKind::MOST_TIMES).min(BlockKind::MOST_TIMES)
    }

    /// Goes piece by piece until one takes time.
    pub(super) fn advance(&mut self, mut run: Run) -> Vec<Happened> {
        let mut happened = Vec::new();
        let mut steps = 0;
        loop {
            steps += 1;
            let is_true =
                |condition: Condition| condition.check.is_true(self.level(condition.object));
            let seconds = match run.step(is_true) {
                Step::End => return happened,
                Step::Rest => 0.0,
                Step::Wait(seconds) => seconds,
                Step::Do(BlockKind::Do {
                    target,
                    effect: Effect::EachState { seconds, rests, curve },
                }) => {
                    let effect = Effect::NextState { seconds, curve };
                    let pieces =
                        [BlockKind::Do { target, effect }, BlockKind::Wait { seconds: rests }];
                    run.walk(pieces, self.states_left(target));
                    continue;
                }
                Step::Do(kind) => {
                    let (more, seconds) = self.apply(&kind, run.source);
                    happened.extend(more);
                    if seconds <= 0.0 && steps < MOST_STEPS {
                        continue;
                    }
                    seconds
                }
            };
            run.wakes = self.now + f64::from(seconds);
            self.runs.push(run);
            return happened;
        }
    }

    /// Says what happened, and how long it takes.
    fn apply(&mut self, kind: &BlockKind, source: ObjectId) -> (Vec<Happened>, f32) {
        match kind {
            BlockKind::Do { target, effect } => {
                let seconds = match effect {
                    Effect::Animate(animation) => animation.delay + animation.seconds,
                    Effect::GoTo { seconds, .. }
                    | Effect::NextState { seconds, .. }
                    | Effect::PreviousState { seconds, .. }
                    | Effect::Morph { seconds, .. } => *seconds,
                    _ => 0.0,
                };
                (self.change(*effect, *target, source), seconds)
            }
            BlockKind::Move { target, by, seconds, curve } => {
                for id in self.diagram.group_of(*target) {
                    if let Some(shape) = self.diagram.shape_mut(id) {
                        let from = shape.frame;
                        shape.translate(egui::Vec2::from(*by));
                        self.cues.push(Cue::Move { id, from, seconds: *seconds, curve: *curve });
                    }
                }
                (Vec::new(), *seconds)
            }
            BlockKind::Turn { to } => {
                self.cues.push(Cue::Turn(*to));
                (Vec::new(), 0.0)
            }
            _ => (Vec::new(), 0.0),
        }
    }
}
