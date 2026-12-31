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

    /// Pulls the shape and those that go with it, as liquid.
    pub fn start_stretch(&mut self, start: Pos2) {
        self.held = None;
        let frames = self.selected_shapes().map(|shape| (shape.id, shape.frame)).collect();
        self.start(Gesture::Stretch { start, pointer: start, frames });
    }

    #[must_use]
    pub fn is_stretched(&self, id: ObjectId) -> bool {
        self.stretches().any(|(one, ..)| one == id)
    }

    /// What stretches now: from where, to where, and how much has followed.
    pub fn stretches(&self) -> impl Iterator<Item = (ObjectId, Rect, Rect, f32)> {
        let stretch = match &self.gesture {
            Some(Gesture::Stretch { start, pointer, frames }) => Some((*pointer - *start, frames)),
            _ => None,
        };
        stretch.into_iter().flat_map(|(by, frames)| {
            frames.iter().map(move |(id, frame)| {
                let reach = frame.size().max_elem() * YuragiCanvas::LIQUID_REACH;
                (*id, *frame, frame.translate(by), (by.length() / reach).min(1.0))
            })
        })
    }

    pub(super) fn finish_stretch(&mut self, by: Vec2, frames: &[(ObjectId, Rect)]) {
        self.change(None, |diagram| {
            for (id, frame) in frames {
                if let Some(shape) = diagram.shape_mut(*id) {
                    let corner = frame.min + by;
                    let corner =
                        Pos2::new(Snapping::on_grid(corner.x), Snapping::on_grid(corner.y));
                    shape.frame = Rect::from_min_size(corner, frame.size());
                }
            }
        });
        for (id, _) in frames {
            self.stage.settle(*id);
        }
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
