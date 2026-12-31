use std::collections::BTreeSet;

use egui::{Context, Vec2};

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

impl Stage {
    pub fn carry(&mut self, ids: impl IntoIterator<Item = ObjectId>) {
        if !self.habits.gestures.is_soft {
            return;
        }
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
