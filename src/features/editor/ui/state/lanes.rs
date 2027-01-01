//! Lanes, and what goes with what is moved, copied or removed.

use egui::Rect;

use super::super::super::data::models::{ObjectId, ShapeKind, Side};
use super::super::super::data::services::Pools;
use super::EditorState;

impl EditorState {
    /// Some things with what they hold: the branches of an idea, and what is
    /// over a lane.
    pub(super) fn with_contents(&self, ids: &[ObjectId]) -> Vec<ObjectId> {
        Pools::with_contents(&self.diagram, &self.ideas().with_branches(ids), false)
    }

    /// The same, with the lanes that are together with the ones that move.
    pub(super) fn that_move_with(&self, ids: &[ObjectId]) -> Vec<ObjectId> {
        Pools::with_contents(&self.diagram, &self.ideas().with_branches(ids), true)
    }

    /// The lane that is selected, alone.
    #[must_use]
    pub fn single_lane(&self) -> Option<ObjectId> {
        self.single_shape().filter(|shape| shape.kind.is_lane()).map(|shape| shape.id)
    }

    /// One more lane, before or after this one.
    pub fn add_lane(&mut self, id: ObjectId, is_before: bool) -> Option<ObjectId> {
        if self.diagram.is_locked(id) {
            return None;
        }
        let new = self.change(None, |diagram| Pools::add(diagram, id, is_before))?;
        self.select([new]);
        Some(new)
    }

    /// What the dots and the keys of a lane add: only along its way.
    pub(super) fn add_lane_on(&mut self, id: ObjectId, side: Side) -> Option<ObjectId> {
        let is_row = self.diagram.shape(id)?.kind == ShapeKind::Lane;
        if is_row == side.is_horizontal() {
            return None;
        }
        self.add_lane(id, matches!(side, Side::Top | Side::Left))
    }

    /// While a figure is pulled. The other lanes follow the one that is.
    pub(super) fn resize_to(&mut self, id: ObjectId, frame: Rect) {
        let is_lane = self.diagram.shape(id).is_some_and(|shape| shape.kind.is_lane());
        let before = self.before_gesture.clone().filter(|_| is_lane);
        if let Some(before) = &before {
            self.diagram = before.clone();
        }
        if let Some(shape) = self.diagram.shape_mut(id) {
            shape.frame = frame;
        }
        if let Some(before) = &before {
            Pools::settle(before, &mut self.diagram);
        }
    }

    pub fn reorder_lane(&mut self, id: ObjectId, is_before: bool) {
        self.change(None, |diagram| Pools::reorder(diagram, id, is_before));
    }
}
