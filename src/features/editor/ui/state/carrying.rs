use std::collections::BTreeSet;

use egui::{Context, Rect, Vec2};

use super::super::super::data::models::ObjectId;
use super::Stage;
use crate::core::motion::SoftBody;

/// What is carried as something soft, and still trembles after it lands.
#[derive(Debug, Default)]
pub struct Carried {
    pub ids: BTreeSet<ObjectId>,
    pub body: SoftBody,
    /// How far it went since the last frame, in its own sizes.
    went: Vec2,
    is_held: bool,
}

/// What is dragged, that can show something on its way.
#[derive(Debug, Default)]
pub struct Dragged {
    ids: BTreeSet<ObjectId>,
    /// It moved since the last frame.
    has_moved: bool,
}

impl Stage {
    /// These ones went after the pointer.
    pub fn drag(&mut self, frames: &[(ObjectId, Rect)]) {
        self.flock.gather(frames);
        let ids = frames.iter().map(|(id, _)| *id).collect();
        self.dragged = Dragged { ids, has_moved: true };
    }

    /// The person let go of what was dragged.
    pub fn land(&mut self) {
        let ids = std::mem::take(&mut self.dragged).ids;
        if !ids.is_empty() {
            self.heard.extend(self.habits.gestures.land.noise);
        }
        let habits = std::mem::take(&mut self.habits);
        if let Some((animation, own)) = habits.land() {
            let ids: Vec<_> = ids.into_iter().collect();
            for id in &ids {
                self.animate(*id, animation, own);
            }
            self.flock.join(&ids);
        }
        self.habits = habits;
    }

    /// The movement of the way begins again when it ends, while it goes on.
    pub(super) fn show_the_way(&mut self) {
        if !std::mem::take(&mut self.dragged.has_moved) {
            return;
        }
        let habits = std::mem::take(&mut self.habits);
        if let Some((animation, own)) = habits.carry() {
            let ids = self.dragged.ids.iter().copied();
            let ids: Vec<_> = ids.filter(|id| !self.acts.contains_key(id)).collect();
            if !ids.is_empty() {
                self.heard.extend(habits.gestures.carry.noise);
            }
            for id in &ids {
                self.animate(*id, animation, own);
            }
            self.flock.join(&ids);
        }
        self.habits = habits;
    }

    pub fn carry(&mut self, ids: impl IntoIterator<Item = ObjectId>) {
        if !self.habits.gestures.is_soft {
            return;
        }
        self.forget_pointer();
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

    pub(super) fn bend(&mut self, ctx: &Context) {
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
}
