//! The plans of a project, in the editor.

use super::super::super::data::models::{ObjectId, Plan};
use super::{Change, EditorState};
use crate::core::theme::YuragiCanvas;

impl EditorState {
    /// Changes its tasks. The figure grows with them, and its rows do not.
    pub fn set_plan(&mut self, id: ObjectId, plan: Plan) {
        self.change(Some(Change::Chip(id)), |diagram| {
            let Some(shape) = diagram.shape_mut(id) else { return };
            let count =
                |plan: &Plan| f32::from(u16::try_from(plan.tasks.len()).unwrap_or(u16::MAX));
            let was = shape.plan.as_ref().map_or(0.0, count);
            let least = YuragiCanvas::SMALLEST;
            let height = shape.frame.height() + (count(&plan) - was) * YuragiCanvas::PLAN_ROW;
            shape.frame.set_height(height.max(least));
            shape.plan = Some(plan);
        });
    }
}
