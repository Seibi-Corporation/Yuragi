use std::collections::BTreeMap;

use egui::{Context, Rect};

use super::super::super::data::models::{Animation, ObjectId, Recipe, Shape};
use super::super::super::data::services::{Cue, Pose};
use crate::core::motion::YuragiCurve;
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
    now: f64,
}

impl Stage {
    /// Lets the time go on. With less movement, everything ends at once.
    pub fn go_on(&mut self, ctx: &Context) {
        self.now = ctx.input(|input| input.time);
        if YuragiMotion::is_reduced(ctx) {
            self.acts.clear();
        }
        let now = self.now;
        self.acts.retain(|_, (act, started)| {
            let started = *started.get_or_insert(now);
            now - started < f64::from(act.seconds())
        });
        if !self.acts.is_empty() {
            ctx.request_repaint();
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.acts.is_empty()
    }

    pub fn clear(&mut self) {
        self.acts.clear();
    }

    pub fn animate(&mut self, id: ObjectId, animation: Animation) {
        self.acts.insert(id, (Act::Animate(animation), None));
    }

    pub fn split(&mut self, id: ObjectId, from: Rect) {
        self.acts.insert(id, (Act::Split { from }, None));
    }

    /// The tremble of something that was pulled and let go.
    pub fn settle(&mut self, id: ObjectId) {
        self.animate(id, Animation::new(Recipe::Jelly, YuragiMotion::SETTLE));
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
        let (act, started) = self.acts.get(&id)?;
        let time = self.now - started.unwrap_or(self.now);
        let time = (time / f64::from(act.seconds())).clamp(0.0, 1.0);
        let time = part(time);
        Some(match act {
            Act::Animate(animation) => Moment::Pose(Pose::of(animation, time)),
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
