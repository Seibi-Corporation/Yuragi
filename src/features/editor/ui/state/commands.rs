//! What a person can do to the diagram in one step.

use std::collections::HashMap;

use egui::{Pos2, Rect, Vec2};

use super::super::super::data::models::{Background, Diagram, ObjectId, ShapeKind, Side};
use super::super::super::data::services::Snapping;
use super::{Change, EditorState, TextDraft};
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

impl EditorState {
    /// Adds a shape around a point and selects it.
    pub fn add_shape(&mut self, kind: ShapeKind, center: Pos2) -> ObjectId {
        let corner = center - kind.size() / 2.0;
        let corner = Pos2::new(Snapping::on_grid(corner.x), Snapping::on_grid(corner.y));
        let frame = self.free_place(Rect::from_min_size(corner, kind.size()), None);
        let id = self.change(None, |diagram| diagram.add(kind, frame, YuragiSwatch::default()));
        self.select([id]);
        id
    }

    /// Adds a shape like `from` on one side of it, already connected.
    pub fn add_neighbor(&mut self, from: ObjectId, side: Side) -> Option<ObjectId> {
        let shape = self.diagram.shape(from)?.clone();
        let step = shape.frame.size() + Vec2::splat(YuragiCanvas::NEIGHBOR_GAP);
        let frame = shape.frame.translate(side.direction() * step);
        let frame = self.free_place(frame, Some(side));
        Some(self.add_connected(from, frame))
    }

    pub(super) fn add_connected(&mut self, from: ObjectId, frame: Rect) -> ObjectId {
        let like = self.diagram.shape(from).map(|shape| (shape.kind, shape.swatch));
        let (kind, swatch) = like.unwrap_or((ShapeKind::Rectangle, YuragiSwatch::default()));
        let id = self.change(None, |diagram| {
            let id = diagram.add(kind, frame, swatch);
            diagram.connect(from, id);
            id
        });
        self.select([id]);
        id
    }

    /// The same frame, moved until it covers no other shape. `side` is the one
    /// it must stay on, so it only moves along it.
    fn free_place(&self, mut frame: Rect, side: Option<Side>) -> Rect {
        let step = match side {
            None => Vec2::splat(YuragiCanvas::COPY_STEP),
            Some(side) if side.is_horizontal() => Vec2::DOWN * YuragiCanvas::COPY_STEP,
            Some(_) => Vec2::RIGHT * YuragiCanvas::COPY_STEP,
        };
        let is_taken = |frame: Rect| {
            self.diagram.shapes().iter().any(|shape| match side {
                // Free shapes may overlap, but never hide one another.
                None => shape.frame.min.distance(frame.min) < 1.0,
                Some(_) => shape.frame.intersects(frame),
            })
        };
        while is_taken(frame) {
            frame = frame.translate(step);
        }
        frame
    }

    /// Joins the selected shapes in the order they were chosen.
    pub fn connect_selection(&mut self) {
        let ids: Vec<_> = self.selected_shapes().map(|shape| shape.id).collect();
        self.change(None, |diagram| {
            for pair in ids.windows(2) {
                diagram.connect(pair[0], pair[1]);
            }
        });
    }

    #[must_use]
    pub fn can_connect(&self) -> bool {
        self.selected_shapes().nth(1).is_some()
    }

    pub fn delete_selection(&mut self) {
        let ids = self.selection.ids().to_vec();
        self.change(None, |diagram| diagram.remove(&ids));
        self.selection.clear();
    }

    pub fn copy_selection(&mut self) {
        let mut copied = self.diagram.clone();
        let extra: Vec<_> = copied
            .shapes()
            .iter()
            .map(|shape| shape.id)
            .filter(|id| !self.selection.contains(*id))
            .collect();
        copied.remove(&extra);
        if !copied.shapes().is_empty() {
            self.clipboard = copied;
        }
    }

    pub fn cut_selection(&mut self) {
        self.copy_selection();
        self.delete_selection();
    }

    /// Pastes a step away. Pasting again goes one step further.
    pub fn paste(&mut self) {
        let step = Vec2::splat(YuragiCanvas::COPY_STEP);
        let ids: Vec<_> = self.clipboard.shapes().iter().map(|shape| shape.id).collect();
        for id in ids {
            if let Some(shape) = self.clipboard.shape_mut(id) {
                shape.frame = shape.frame.translate(step);
            }
        }
        let copied = self.clipboard.clone();
        self.insert(&copied);
    }

    pub fn duplicate_selection(&mut self) {
        let kept = self.clipboard.clone();
        self.copy_selection();
        if self.selected_shapes().next().is_some() {
            self.paste();
        }
        self.clipboard = kept;
    }

    fn insert(&mut self, copied: &Diagram) {
        let ids: Vec<_> = self.change(None, |diagram| {
            let mut new_ids = HashMap::new();
            for shape in copied.shapes() {
                new_ids.insert(shape.id, diagram.add_copy(shape));
            }
            for one in copied.connectors() {
                if let (Some(from), Some(to)) = (new_ids.get(&one.from), new_ids.get(&one.to)) {
                    diagram.connect(*from, *to);
                }
            }
            copied.shapes().iter().filter_map(|shape| new_ids.get(&shape.id).copied()).collect()
        });
        if !ids.is_empty() {
            self.select(ids);
        }
    }

    /// Moves the selection a little, as the arrow keys do.
    pub fn nudge(&mut self, by: Vec2) {
        let ids = self.selection.ids().to_vec();
        self.change(Some(Change::Nudge(ids.clone())), |diagram| {
            for id in ids {
                if let Some(shape) = diagram.shape_mut(id) {
                    shape.frame = shape.frame.translate(by);
                }
            }
        });
    }

    pub fn set_frame(&mut self, id: ObjectId, frame: Rect) {
        let size = frame.size().max(Vec2::splat(YuragiCanvas::SHAPE_MIN));
        self.change(Some(Change::Frame(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.frame = Rect::from_min_size(frame.min, size);
            }
        });
    }

    pub fn set_swatch(&mut self, swatch: YuragiSwatch) {
        let ids = self.selection.ids().to_vec();
        self.change(None, |diagram| {
            for id in ids {
                if let Some(shape) = diagram.shape_mut(id) {
                    shape.swatch = swatch;
                }
            }
        });
    }

    pub fn set_background(&mut self, background: Background) {
        self.change(None, |diagram| diagram.background = background);
    }

    pub fn bring_to_front(&mut self) {
        let ids = self.selection.ids().to_vec();
        self.change(None, |diagram| diagram.bring_to_front(&ids));
    }

    pub fn send_to_back(&mut self) {
        let ids = self.selection.ids().to_vec();
        self.change(None, |diagram| diagram.send_to_back(&ids));
    }

    pub fn undo(&mut self) {
        self.history.undo(&mut self.diagram);
        self.forget_missing();
    }

    pub fn redo(&mut self) {
        self.history.redo(&mut self.diagram);
        self.forget_missing();
    }

    fn forget_missing(&mut self) {
        let diagram = &self.diagram;
        self.selection.retain(|id| diagram.contains(id));
        self.draft = None;
    }

    /// Opens the text of a shape. `typed` replaces the one it had.
    pub fn start_text(&mut self, id: ObjectId, typed: Option<String>) {
        if let Some(shape) = self.diagram.shape(id) {
            let text = typed.unwrap_or_else(|| shape.text.clone());
            self.select([id]);
            self.draft = Some(TextDraft { id, text, is_new: true });
        }
    }

    /// Keeps the text. The shape grows when it needs `height` to show it all.
    pub fn finish_text(&mut self, height: f32) {
        let Some(draft) = self.draft.take() else { return };
        self.change(None, |diagram| {
            if let Some(shape) = diagram.shape_mut(draft.id) {
                shape.text = draft.text.trim().to_owned();
                if height > shape.frame.height() {
                    let height = (height / YuragiCanvas::SNAP).ceil() * YuragiCanvas::SNAP;
                    shape.frame.set_height(height);
                }
            }
        });
    }

    /// Leaves the text as it was.
    pub fn cancel_text(&mut self) {
        self.draft = None;
    }

    pub fn fit_all(&mut self) {
        match self.diagram.bounds() {
            Some(bounds) => self.camera.fit(bounds),
            None => self.camera.reset_zoom(),
        }
    }
}
