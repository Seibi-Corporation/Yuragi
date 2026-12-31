use std::collections::{BTreeMap, BTreeSet, VecDeque};

use egui::Rect;

use super::super::models::{
    Animation, BlockKind, Condition, Diagram, Effect, Event, Noise, ObjectId, Shape, ShapeKind,
};
use super::circuit::Circuit;
use super::cubes::World;
use super::player_stories::Telling;
use super::script_run::{Run, Step};
use super::traces::Traces;
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiMotion;

/// How many times one object can change by one action. Two switches that turn
/// each other on and off would never end.
const MOST_CHANGES: u32 = 8;
/// How many pieces a script can go through at once. The rest waits for the
/// next frame, so a large repetition does not stop the window.
const MOST_STEPS: u32 = 2000;

/// A diagram that is being used: its parts answer, and the one that is drawn
/// stays as it was.
#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub(super) diagram: Diagram,
    pub(super) runs: Vec<Run>,
    pub(super) now: f64,
    /// The clock of the app the last time it was looked at.
    last: Option<f64>,
    /// How fast the time goes, or nothing while it rests.
    pub(super) pace: f32,
    pub(super) is_paused: bool,
    pub(super) traces: Traces,
    pub(super) hidden: BTreeSet<ObjectId>,
    /// The movements that began and nobody has shown yet.
    pub(super) cues: Vec<Cue>,
    pub(super) circuit: Option<Circuit>,
    /// The blocks with energy, and how far their clock is.
    pub(super) world: Option<World>,
    pub(super) cube_clock: u64,
    /// The stories, and until where they are going.
    pub(super) stories: BTreeMap<ObjectId, Telling>,
    /// The ones that are dragged, and when they last answered to it.
    pub(super) dragged: BTreeMap<ObjectId, f64>,
}

/// A movement that begins now.
#[derive(Debug, Clone, PartialEq)]
pub enum Cue {
    Animate(ObjectId, Animation),
    Sound {
        noise: Noise,
        volume: f32,
    },
    /// It is already gone, and it goes out like this.
    Leave {
        was: Box<Shape>,
        animation: Animation,
    },
    /// A block plays it, so many half tones over the first one.
    Note(u8),
    /// It was seen here, and it already is in its new place.
    Move {
        id: ObjectId,
        from: Rect,
        seconds: f32,
        curve: YuragiCurve,
    },
    /// It was like this, and it already is something else.
    Morph {
        was: Box<Shape>,
        seconds: f32,
        curve: YuragiCurve,
    },
}

/// Something that happened and still has to be answered.
pub type Happened = (ObjectId, Event);

impl Player {
    #[must_use]
    pub fn start(diagram: &Diagram) -> Self {
        let mut player = Self {
            diagram: diagram.clone(),
            runs: Vec::new(),
            now: 0.0,
            last: None,
            pace: 1.0,
            is_paused: false,
            traces: Traces::default(),
            hidden: BTreeSet::new(),
            cues: Vec::new(),
            circuit: Circuit::of(diagram),
            world: World::of(diagram),
            cube_clock: 0,
            stories: Telling::all(diagram),
            dragged: BTreeMap::new(),
        };
        for shape in diagram.shapes() {
            player.cues.extend(shape.entrance.map(|entrance| Cue::Animate(shape.id, entrance)));
        }
        let objects: Vec<_> =
            diagram.shapes().iter().map(|shape| (shape.id, shape.level)).collect();
        if let Some(circuit) = &player.circuit {
            player.traces = Traces::of(diagram, circuit);
        }
        // What starts on already lights what it is joined to.
        for (id, _) in objects.iter().filter(|(_, level)| *level > 0.0) {
            player.answer(vec![(*id, Event::Changed)]);
        }
        player.run_circuit();
        player.answer(objects.iter().map(|(id, _)| (*id, Event::Started)).collect());
        player.run_circuit();
        player.show_cubes();
        player
    }

    #[must_use]
    pub const fn diagram(&self) -> &Diagram {
        &self.diagram
    }

    /// The movements that began since the last time.
    pub fn take_cues(&mut self) -> Vec<Cue> {
        std::mem::take(&mut self.cues)
    }

    #[must_use]
    pub fn is_hidden(&self, id: ObjectId) -> bool {
        self.hidden.contains(&id)
    }

    /// A person can do something with it.
    #[must_use]
    pub fn is_usable(&self, shape: &Shape) -> bool {
        let is_control =
            matches!(shape.kind, ShapeKind::Switch | ShapeKind::Button | ShapeKind::Slider);
        let is_cube = shape.cube.is_some_and(|cube| cube.kind.is_usable());
        let is_pressed = shape.chip.is_some_and(|chip| chip.kind.is_pressed());
        is_control
            || is_pressed
            || is_cube
            || self.is_movable(shape.id)
            || self.diagram.scripts_of(shape.id).any(|script| script.when == Event::Pressed)
    }

    /// The person pressed an object. A switch turns, and a button turns what
    /// it is joined to.
    pub fn press(&mut self, id: ObjectId) {
        let Some(kind) = self.diagram.shape(id).map(|shape| shape.kind) else { return };
        let mut happened = vec![(id, Event::Pressed)];
        match kind {
            ShapeKind::Cube => self.press_cube(id),
            ShapeKind::Switch => happened.extend(self.toggle(id)),
            ShapeKind::Button if self.is_in_circuit(id) => happened.extend(self.toggle(id)),
            ShapeKind::Button => {
                for target in self.joined(id) {
                    if !self.start_or_rest(target) {
                        happened.extend(self.toggle(target));
                    }
                }
            }
            _ => {}
        }
        self.answer(happened);
        self.run_circuit();
        self.show_cubes();
    }

    /// The person moved a slider.
    pub fn slide(&mut self, id: ObjectId, level: f32) {
        let happened = self.set_level(id, level);
        self.answer(happened);
        self.run_circuit();
        self.show_cubes();
    }

    /// Follows everything that comes from what happened, until it is quiet.
    pub(super) fn answer(&mut self, happened: Vec<Happened>) {
        let mut waiting = VecDeque::from(happened);
        let mut changes: BTreeMap<ObjectId, u32> = BTreeMap::new();
        while let Some((id, event)) = waiting.pop_front() {
            if event == Event::Changed {
                let count = changes.entry(id).or_default();
                *count += 1;
                if *count > MOST_CHANGES {
                    continue;
                }
                let level = self.level(id);
                for target in self.joined(id) {
                    waiting.extend(self.receive(target, level, id));
                }
            }
            let scripts = self.diagram.scripts_of(id).filter(|script| script.when == event);
            let begins: Vec<Run> = scripts.map(|script| Run::of(script, self.now)).collect();
            for run in begins {
                // One that is still going begins again.
                self.runs.retain(|other| other.script != run.script);
                waiting.extend(self.advance(run));
            }
        }
    }

    /// Lets the time go on, with the clock of the app.
    pub fn go_on(&mut self, clock: f64) {
        let passed = clock - self.last.replace(clock).unwrap_or(clock);
        if self.is_paused {
            return;
        }
        self.now += passed * f64::from(self.pace);
        self.go_on_now();
    }

    pub(super) fn go_on_now(&mut self) {
        let ready = |run: &Run| run.wakes <= self.now;
        let (ready, asleep): (Vec<_>, Vec<_>) = self.runs.drain(..).partition(ready);
        self.runs = asleep;
        for run in ready {
            let happened = self.advance(run);
            self.answer(happened);
        }
        self.run_clocks(self.now);
        self.run_cubes();
        self.run_stories();
    }

    /// How long until the next piece. `None` when nothing is going on.
    #[must_use]
    pub fn rests(&self) -> Option<f64> {
        if self.is_paused {
            return None;
        }
        let wakes = self.runs.iter().map(|run| (run.wakes - self.now).max(0.0));
        let clock = self.circuit.as_ref().and_then(Circuit::rests);
        let is_busy = self.world.as_ref().is_some_and(World::is_busy);
        let next = (self.cube_clock + 1) as f64 / YuragiMotion::CUBE_TICKS - self.now;
        let cubes = is_busy.then_some(next.max(0.0));
        let rests =
            wakes.chain(clock).chain(cubes).chain(self.story_rests()).min_by(f64::total_cmp);
        rests.map(|rests| rests / f64::from(self.pace))
    }

    /// Goes piece by piece until one takes time.
    fn advance(&mut self, mut run: Run) -> Vec<Happened> {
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
                    Effect::GoTo { seconds, .. } | Effect::NextState { seconds, .. } => *seconds,
                    Effect::Morph { seconds, .. } => *seconds,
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
            _ => (Vec::new(), 0.0),
        }
    }
}
