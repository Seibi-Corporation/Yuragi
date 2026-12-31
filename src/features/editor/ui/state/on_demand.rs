//! The movements that a person asks for with a key held down: Ctrl and A to
//! stretch, Ctrl and D for a copy that splits off.

use egui::{Pos2, Rect, Vec2};

use super::super::super::data::models::{ObjectId, Side};
use super::super::super::data::services::Snapping;
use super::{EditorState, Gesture};
use crate::core::theme::YuragiCanvas;

/// A key whose own command waits until it is let go, because a drag or a click
/// may ask for something else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    SelectAll,
    Duplicate,
}

impl EditorState {
    pub const fn hold(&mut self, held: Held) {
        self.held = Some(held);
    }

    #[must_use]
    pub const fn held(&self) -> Option<Held> {
        self.held
    }

    /// The key was let go: its command happens, unless it was used already.
    pub fn let_go(&mut self) {
        match self.held.take() {
            Some(Held::SelectAll) => self.select_all(),
            Some(Held::Duplicate) => self.duplicate_selection(),
            None => {}
        }
    }

    /// Carries the shape and those that go with it, as something soft.
    pub fn start_stretch(&mut self, start: Pos2) {
        self.held = None;
        let frames: Vec<_> = self.selected_shapes().map(|shape| (shape.id, shape.frame)).collect();
        self.stage.carry(frames.iter().map(|(id, _)| *id));
        self.start(Gesture::Stretch { start, pointer: start, frames });
    }

    pub(super) fn stretch_to(&mut self, start: Pos2, pointer: Pos2, frames: &[(ObjectId, Rect)]) {
        let size = frames.iter().map(|(_, frame)| *frame).reduce(Rect::union);
        let was = match &self.gesture {
            Some(Gesture::Stretch { pointer, .. }) => *pointer,
            _ => start,
        };
        if let Some(size) = size.map(|frame| frame.size().min_elem().max(1.0)) {
            self.stage.pull((pointer - was) / size);
        }
        self.stage.drag(frames.iter().map(|(id, _)| *id));
        for (id, frame) in frames {
            if let Some(shape) = self.diagram.shape_mut(*id) {
                shape.frame = frame.translate(pointer - start);
            }
        }
        self.gesture = Some(Gesture::Stretch { start, pointer, frames: frames.to_vec() });
    }

    /// It lands on the grid, and trembles.
    pub(super) fn finish_stretch(&mut self, frames: &[(ObjectId, Rect)]) {
        for (id, _) in frames {
            if let Some(shape) = self.diagram.shape_mut(*id) {
                let corner = shape.frame.min;
                let corner = Pos2::new(Snapping::on_grid(corner.x), Snapping::on_grid(corner.y));
                let was = shape.frame;
                shape.frame = Rect::from_min_size(corner, was.size());
                self.stage.slide(*id, was, shape.frame);
            }
        }
        self.stage.let_go();
    }

    /// A copy that comes out of the shape like a drop, to its right.
    pub fn split_copy(&mut self, id: ObjectId) {
        self.held = None;
        let group = self.diagram.group_of(id);
        let content = self.diagram.only(&group);
        let Some(bounds) = content.bounds() else { return };
        let step = bounds.width() + YuragiCanvas::NEIGHBOR_GAP;
        let place = self.free_place(bounds.translate(Vec2::RIGHT * step), Some(Side::Right));
        let by = place.min - bounds.min;
        let copies = self.change(None, |diagram| diagram.insert(&content, by));
        for (copy, shape) in copies.iter().zip(content.shapes()) {
            self.stage.split(*copy, shape.frame);
        }
        self.select(copies);
    }
}
