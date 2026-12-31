use egui::Vec2;

use super::super::models::{Event, ObjectId};
use super::Player;
use crate::core::theme::YuragiMotion;

/// What a person takes from one place to another while the diagram is used.
impl Player {
    /// Something answers when it is dragged or let go.
    #[must_use]
    pub fn is_movable(&self, id: ObjectId) -> bool {
        let mut scripts = self.diagram.scripts_of(id);
        scripts.any(|script| matches!(script.when, Event::Dragged | Event::Dropped))
    }

    /// It goes this far, with its group. It answers on the way, and again when
    /// that answer ends.
    pub fn drag(&mut self, id: ObjectId, by: Vec2) {
        for one in self.diagram.group_of(id) {
            if let Some(shape) = self.diagram.shape_mut(one) {
                shape.translate(by);
            }
        }
        let scripts = self.diagram.scripts_of(id).filter(|script| script.when == Event::Dragged);
        let scripts: Vec<_> = scripts.map(|script| script.id).collect();
        let is_busy = self.runs.iter().any(|run| scripts.contains(&run.script));
        let last = self.dragged.get(&id).copied();
        let is_soon = last.is_some_and(|last| self.now - last < YuragiMotion::DRAG_AGAIN);
        if !is_busy && !is_soon {
            self.dragged.insert(id, self.now);
            self.answer(vec![(id, Event::Dragged)]);
            self.run_circuit();
        }
    }

    /// The person lets go of it.
    pub fn drop_it(&mut self, id: ObjectId) {
        if self.dragged.remove(&id).is_some() {
            self.answer(vec![(id, Event::Dropped)]);
            self.run_circuit();
        }
    }
}
