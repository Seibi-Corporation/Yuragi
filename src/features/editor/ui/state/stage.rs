use std::collections::BTreeMap;
use std::sync::Arc;

use egui::{Context, Rect, vec2};

use super::super::super::data::models::{
    Animation, Diagram, ObjectId, OwnAnimation, Pose, Shape, Tint,
};
use super::super::super::data::services::Cue;
use super::act::{Act, Travel};
use super::carrying::Carried;
use super::habits::{Habits, Leave};
use crate::core::motion::{Glide, SoftBody, YuragiCurve};
use crate::core::theme::YuragiMotion;

/// How a shape is right now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Moment<'a> {
    Pose(Pose),
    /// Out of shape, because it is carried.
    Soft(SoftBody),
    /// `done` can go past 1 with a curve that comes back.
    Morph {
        was: &'a Shape,
        done: f32,
    },
    Split {
        from: Rect,
        done: f32,
    },
}

/// The movements of this moment. The diagram already is as it will be when
/// they end, so to skip them all changes nothing.
#[derive(Debug, Default)]
pub struct Stage {
    acts: BTreeMap<ObjectId, (Act, Option<f64>)>,
    /// What is left of the pose that an animation interrupted.
    left: BTreeMap<ObjectId, Glide<6>>,
    /// The frames that are on their way to their place.
    slides: BTreeMap<ObjectId, Glide<4>>,
    /// The ones that a script moves, with their own time.
    travels: BTreeMap<ObjectId, (Travel, Option<f64>)>,
    leaving: Vec<(Arc<Shape>, Leave, Option<f64>)>,
    pub habits: Habits,
    /// The person asked for less movement.
    is_still: bool,
    now: f64,
    pub(super) carried: Option<Carried>,
    /// How the timeline says that each object is at the moment that is seen.
    pub(super) film: Option<BTreeMap<ObjectId, Pose>>,
    /// The colors that it changes.
    pub(super) tints: BTreeMap<ObjectId, Tint>,
}

impl Stage {
    /// Lets the time go on. With less movement, everything ends at once.
    pub fn go_on(&mut self, ctx: &Context) {
        self.now = ctx.input(|input| input.time);
        self.is_still = YuragiMotion::is_reduced(ctx);
        if self.is_still {
            self.clear();
        }
        let seconds = ctx.input(|input| input.stable_dt);
        self.slides.retain(|_, glide| {
            glide.go_on(seconds);
            !glide.has_arrived()
        });
        self.left.retain(|_, glide| {
            glide.go_on(seconds);
            !glide.has_arrived()
        });
        self.bend(ctx);
        let now = self.now;
        for (_, started) in self.acts.values_mut() {
            started.get_or_insert(now);
        }
        self.finish(now);
        self.travels.retain(|_, (travel, started)| {
            now - *started.get_or_insert(now) < f64::from(travel.seconds)
        });
        self.leaving.retain_mut(|(_, leave, started)| {
            now - *started.get_or_insert(now) < f64::from(leave.seconds())
        });
        if !(self.acts.is_empty()
            && self.slides.is_empty()
            && self.leaving.is_empty()
            && self.travels.is_empty())
        {
            ctx.request_repaint();
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.is_acting()
            && self.slides.is_empty()
            && self.leaving.is_empty()
            && self.travels.is_empty()
    }

    /// Something is out of its usual look, and not only on its way.
    #[must_use]
    pub fn is_acting(&self) -> bool {
        !self.acts.is_empty() || self.carried.is_some()
    }

    /// The diagram changed in one step: what moved goes to its new place, what
    /// is new comes in, and what is not there any more goes out.
    pub fn follow_change(&mut self, before: &Diagram, after: &Diagram) {
        if self.is_still {
            return;
        }
        let is_same = |(one, two): &(&Arc<Shape>, &Arc<Shape>)| Arc::ptr_eq(one, two);
        let (old, new) = (before.shapes(), after.shapes());
        let same = old.iter().zip(new).take_while(is_same).count();
        let (old, new) = (&old[same..], &new[same..]);
        let changed: Vec<_> = new
            .iter()
            .filter(|shape| before.shape(shape.id).is_none_or(|was| was.frame != shape.frame))
            .collect();
        let gone: Vec<_> = old.iter().filter(|shape| after.shape(shape.id).is_none()).collect();
        if changed.len() + gone.len() > YuragiMotion::CROWD {
            return;
        }
        for shape in changed {
            match before.shape(shape.id) {
                Some(was) => self.slide(shape.id, was.frame, shape.frame),
                None => {
                    let habits = std::mem::take(&mut self.habits);
                    if let Some((animation, own)) = habits.appear() {
                        self.animate(shape.id, animation, own);
                    }
                    self.habits = habits;
                }
            }
        }
        if let Some(leave) = self.habits.leave() {
            let gone = gone.into_iter().map(|shape| (Arc::clone(shape), leave.clone(), None));
            self.leaving.extend(gone);
        }
    }

    /// It was seen in `from`, and its place is another now.
    pub fn slide(&mut self, id: ObjectId, from: Rect, to: Rect) {
        if !self.is_still {
            let glide = self.slides.entry(id).or_default();
            let (near, far) = (from.min - to.min, from.max - to.max);
            glide.push([near.x, near.y, far.x, far.y]);
        }
    }

    /// Where a shape is seen now.
    #[must_use]
    pub fn frame(&self, shape: &Shape) -> Rect {
        let travel = self.travels.get(&shape.id);
        let frame = travel.map_or(shape.frame, |(travel, started)| {
            let time = self.now - started.unwrap_or(self.now);
            travel.frame(shape.frame, part(time / f64::from(travel.seconds)))
        });
        let Some(glide) = self.slides.get(&shape.id) else { return frame };
        let [left, top, right, bottom] = glide.away();
        Rect::from_min_max(frame.min + vec2(left, top), frame.max + vec2(right, bottom))
    }

    /// The shapes that go out, and how each one is seen.
    pub fn leaving(&self) -> impl Iterator<Item = (&Shape, Pose)> {
        self.leaving.iter().map(|(shape, leave, started)| {
            let time = self.now - started.unwrap_or(self.now);
            let done = part((time / f64::from(leave.seconds())).min(1.0));
            (shape.as_ref(), leave.pose(done))
        })
    }

    pub fn clear(&mut self) {
        self.acts.clear();
        self.left.clear();
        self.slides.clear();
        self.leaving.clear();
        self.travels.clear();
        self.carried = None;
    }

    pub fn animate(&mut self, id: ObjectId, animation: Animation, own: Option<&OwnAnimation>) {
        if self.is_still {
            return;
        }
        let act = Act::Animate(animation, own.cloned().map(Arc::new));
        // From how it is seen now, or it would jump.
        if let Some(Moment::Pose(pose)) = self.moment(id) {
            self.come_from(id, pose, act.pose(0.0));
        }
        self.acts.insert(id, (act, None));
    }

    /// What is left between how it was seen and how it would be seen.
    fn come_from(&mut self, id: ObjectId, was: Pose, now: Pose) {
        let (was, now) = (was.numbers(), now.numbers());
        let mut glide = Glide::default();
        glide.push(std::array::from_fn(|index| was[index] - now[index]));
        self.left.insert(id, glide);
    }

    /// An animation can end in another pose, and from there it comes back.
    fn finish(&mut self, now: f64) {
        let ended: Vec<_> = self
            .acts
            .iter()
            .filter(|(_, (act, started))| {
                let whole = f64::from(act.delay() + act.seconds());
                started.is_some_and(|started| now - started >= whole)
            })
            .map(|(id, (act, _))| (*id, act.pose(1.0)))
            .collect();
        for (id, pose) in ended {
            self.acts.remove(&id);
            if pose != Pose::STILL {
                self.come_from(id, pose, Pose::STILL);
                self.acts.insert(id, (Act::Back, Some(now)));
            }
        }
    }

    pub fn split(&mut self, id: ObjectId, from: Rect) {
        self.acts.insert(id, (Act::Split { from }, None));
    }

    pub fn follow(&mut self, cue: Cue, diagram: &Diagram) {
        match cue {
            Cue::Animate(id, animation) => {
                let own = animation.own().and_then(|own| diagram.animations().get(&own));
                self.animate(id, animation, own);
            }
            Cue::Move { id, from, seconds, curve } => {
                if self.is_still || seconds <= 0.0 {
                    return;
                }
                // From where it is seen, when another one has not ended.
                let now = self.travels.get(&id).map_or(from, |(travel, started)| {
                    let time = self.now - started.unwrap_or(self.now);
                    travel.frame(from, part(time / f64::from(travel.seconds)))
                });
                self.travels.insert(id, (Travel { from: now, seconds, curve }, None));
            }
            Cue::Morph { was, seconds, curve } => {
                let act = Act::Morph { was: was.clone(), seconds, curve };
                self.acts.insert(was.id, (act, None));
            }
        }
    }

    #[must_use]
    pub fn moment(&self, id: ObjectId) -> Option<Moment<'_>> {
        let Some((act, started)) = self.acts.get(&id) else {
            let carried = self.carried.as_ref().filter(|carried| carried.ids.contains(&id));
            if let Some(carried) = carried {
                return Some(Moment::Soft(carried.body));
            }
            let pose = self.film.as_ref()?.get(&id).copied()?;
            return (pose != Pose::STILL).then_some(Moment::Pose(pose));
        };
        let time = self.now - started.unwrap_or(self.now) - f64::from(act.delay());
        if time < 0.0 {
            // It has not come in yet.
            return Some(Moment::Pose(Pose { opacity: 0.0, ..act.pose(0.0) }));
        }
        let time = (time / f64::from(act.seconds())).clamp(0.0, 1.0);
        let time = part(time);
        Some(match act {
            Act::Animate(..) | Act::Back => {
                let away = self.left.get(&id).map(Glide::away).unwrap_or_default();
                Moment::Pose(act.pose(time).away(away))
            }
            Act::Morph { was, curve, .. } => Moment::Morph { was, done: curve.at(time) },
            Act::Split { from } => {
                Moment::Split { from: *from, done: YuragiCurve::OVERSHOOT.at(time) }
            }
        })
    }
}

/// From 0 to 1, a small number is enough.
#[expect(clippy::cast_possible_truncation, reason = "between zero and one")]
const fn part(time: f64) -> f32 {
    time as f32
}
