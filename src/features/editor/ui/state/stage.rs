use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use egui::{Context, Rect, Vec2, vec2};

use super::super::super::data::models::{Animation, Diagram, ObjectId, Recipe, Shape};
use super::super::super::data::services::{Cue, Pose};
use crate::core::motion::{Glide, SoftBody, YuragiCurve};
use crate::core::theme::YuragiMotion;

/// A movement that goes on.
#[derive(Debug, Clone, PartialEq)]
enum Act {
    Animate(Animation),
    Morph {
        was: Box<Shape>,
        seconds: f32,
        curve: YuragiCurve,
    },
    /// It comes out of the frame of another one, like a drop.
    Split {
        from: Rect,
    },
}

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
    leaving: Vec<(Arc<Shape>, Option<f64>)>,
    /// The person asked for less movement.
    is_still: bool,
    now: f64,
    carried: Option<Carried>,
}

/// What is carried as something soft, and still trembles after it lands.
#[derive(Debug, Default)]
struct Carried {
    ids: BTreeSet<ObjectId>,
    body: SoftBody,
    /// How far it went since the last frame, in its own sizes.
    went: Vec2,
    is_held: bool,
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
        self.acts.retain(|_, (act, started)| {
            let started = *started.get_or_insert(now);
            now - started < f64::from(act.seconds())
        });
        self.leaving.retain_mut(|(_, started)| {
            now - *started.get_or_insert(now) < f64::from(YuragiMotion::SHORT)
        });
        if !(self.acts.is_empty() && self.slides.is_empty() && self.leaving.is_empty()) {
            ctx.request_repaint();
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.is_acting() && self.slides.is_empty() && self.leaving.is_empty()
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
                None => self.animate(shape.id, Animation::new(Recipe::Pop, YuragiMotion::MEDIUM)),
            }
        }
        self.leaving.extend(gone.into_iter().map(|shape| (Arc::clone(shape), None)));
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
        let Some(glide) = self.slides.get(&shape.id) else { return shape.frame };
        let [left, top, right, bottom] = glide.away();
        let frame = shape.frame;
        Rect::from_min_max(frame.min + vec2(left, top), frame.max + vec2(right, bottom))
    }

    /// The shapes that go out, and how much is done.
    pub fn leaving(&self) -> impl Iterator<Item = (&Shape, f32)> {
        self.leaving.iter().map(|(shape, started)| {
            let time = self.now - started.unwrap_or(self.now);
            (shape.as_ref(), part((time / f64::from(YuragiMotion::SHORT)).min(1.0)))
        })
    }

    pub fn carry(&mut self, ids: impl IntoIterator<Item = ObjectId>) {
        let ids = ids.into_iter().collect();
        self.carried = Some(Carried { ids, is_held: true, ..Carried::default() });
    }

    /// It was moved this much, in its own sizes.
    pub fn pull(&mut self, by: Vec2) {
        if let Some(carried) = &mut self.carried {
            carried.went += by;
        }
    }

    pub const fn let_go(&mut self) {
        if let Some(carried) = &mut self.carried {
            carried.is_held = false;
        }
    }

    fn bend(&mut self, ctx: &Context) {
        let Some(carried) = &mut self.carried else { return };
        let seconds = ctx.input(|input| input.stable_dt).max(f32::EPSILON);
        let travel = std::mem::take(&mut carried.went) / seconds;
        carried.body.go_on(travel, seconds);
        if !carried.body.is_still() {
            ctx.request_repaint();
        } else if !carried.is_held {
            self.carried = None;
        }
    }

    pub fn clear(&mut self) {
        self.acts.clear();
        self.left.clear();
        self.slides.clear();
        self.leaving.clear();
        self.carried = None;
    }

    pub fn animate(&mut self, id: ObjectId, animation: Animation) {
        if self.is_still {
            return;
        }
        // From how it is seen now, or it would jump.
        if let Some(Moment::Pose(pose)) = self.moment(id) {
            let new = Pose::of(&animation, 0.0).numbers();
            let old = pose.numbers();
            let glide = self.left.entry(id).or_default();
            *glide = Glide::default();
            glide.push(std::array::from_fn(|index| old[index] - new[index]));
        }
        self.acts.insert(id, (Act::Animate(animation), None));
    }

    pub fn split(&mut self, id: ObjectId, from: Rect) {
        self.acts.insert(id, (Act::Split { from }, None));
    }

    pub fn follow(&mut self, cue: Cue) {
        match cue {
            Cue::Animate(id, animation) => self.animate(id, animation),
            Cue::Morph { was, seconds, curve } => {
                let act = Act::Morph { was: Box::new(was.clone()), seconds, curve };
                self.acts.insert(was.id, (act, None));
            }
        }
    }

    #[must_use]
    pub fn moment(&self, id: ObjectId) -> Option<Moment<'_>> {
        let Some((act, started)) = self.acts.get(&id) else {
            let carried = self.carried.as_ref()?;
            return carried.ids.contains(&id).then_some(Moment::Soft(carried.body));
        };
        let time = self.now - started.unwrap_or(self.now);
        let time = (time / f64::from(act.seconds())).clamp(0.0, 1.0);
        let time = part(time);
        Some(match act {
            Act::Animate(animation) => {
                let away = self.left.get(&id).map(Glide::away).unwrap_or_default();
                Moment::Pose(Pose::of(animation, time).away(away))
            }
            Act::Morph { was, curve, .. } => Moment::Morph { was, done: curve.at(time) },
            Act::Split { from } => {
                Moment::Split { from: *from, done: YuragiCurve::OVERSHOOT.at(time) }
            }
        })
    }
}

impl Act {
    const fn seconds(&self) -> f32 {
        match self {
            Self::Animate(animation) => animation.seconds,
            Self::Morph { seconds, .. } => *seconds,
            Self::Split { .. } => YuragiMotion::SPLIT,
        }
    }
}

/// From 0 to 1, a small number is enough.
#[expect(clippy::cast_possible_truncation, reason = "between zero and one")]
const fn part(time: f64) -> f32 {
    time as f32
}
