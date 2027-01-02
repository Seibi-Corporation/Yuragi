//! What a person can do to the diagram in one step.

use std::sync::Arc;

use egui::{Pos2, Rect, Vec2};

use super::super::super::data::models::{
    Background, Diagram, End, Flow, ObjectId, Paint, Shape, ShapeKind, Side, Texture,
};
use super::super::super::data::services::Snapping;
use super::{Camera, Change, EditorState, TextDraft};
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
        if let Some(idea) = self.diagram.shape(from).filter(|shape| shape.is_idea) {
            return self.add_idea_on(idea.id, side);
        }
        if self.diagram.shape(from)?.kind.is_lane() {
            return self.add_lane_on(from, side);
        }
        let shape = self.diagram.shape(from)?.clone();
        let step = shape.frame.size() + Vec2::splat(YuragiCanvas::NEIGHBOR_GAP);
        let frame = shape.frame.translate(side.direction() * step);
        let frame = self.free_place(frame, Some(side));
        Some(self.add_connected(from, frame))
    }

    pub(super) fn add_connected(&mut self, from: impl Into<End>, frame: Rect) -> ObjectId {
        let from = from.into();
        let like = self.diagram.shape(from.shape).map(|shape| (shape.kind, shape.swatch));
        let (kind, swatch) = like
            .filter(|(kind, _)| {
                !matches!(kind, ShapeKind::Picture | ShapeKind::Drawing | ShapeKind::Chip)
            })
            .unwrap_or((ShapeKind::Rounded, YuragiSwatch::default()));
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
    pub(super) fn free_place(&self, mut frame: Rect, side: Option<Side>) -> Rect {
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
        let ends = ids
            .windows(2)
            .map(|pair| (self.end_on(pair[0], Flow::Out), self.end_on(pair[1], Flow::In)));
        let ends: Vec<_> = ends.collect();
        self.change(None, |diagram| {
            for (from, to) in ends {
                diagram.connect(from, to);
            }
        });
    }

    #[must_use]
    pub fn can_connect(&self) -> bool {
        self.selected_shapes().nth(1).is_some()
    }

    pub fn delete_selection(&mut self) {
        // What is locked stays, and stays selected: so it is seen why.
        let ids = self.free(&self.with_contents(self.selection.ids()));
        self.change(None, |diagram| {
            diagram.hand_over(&ids);
            diagram.remove(&ids);
        });
        self.selection.retain(|id| !ids.contains(&id));
    }

    /// Moves the selection a little, as the arrow keys do.
    pub fn nudge(&mut self, by: Vec2) {
        let by = self.step_of(by);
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
        self.paint(&ids, swatch);
    }

    /// Covers the selected figures with a texture, or takes it off.
    pub fn set_texture(&mut self, texture: Option<Texture>) {
        let ids = self.selection.ids().to_vec();
        self.change(Some(Change::Texture), |diagram| {
            for id in ids {
                if let Some(shape) = diagram.shape_mut(id) {
                    shape.texture = texture;
                }
            }
        });
    }

    pub fn paint(&mut self, ids: &[ObjectId], swatch: YuragiSwatch) {
        self.change(None, |diagram| {
            for id in ids {
                if let Some(shape) = diagram.shape_mut(*id) {
                    shape.swatch = swatch;
                    // The palette goes over the colors that it brought.
                    if let Some(drawing) = &shape.drawing
                        && let Some(paint) = drawing.paint()
                    {
                        let paint = Paint { follows_palette: true, ..paint };
                        shape.drawing = Some(drawing.painted(Some(paint)));
                    }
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
        let before = self.diagram.clone();
        self.history.undo(&mut self.diagram);
        self.follow_step(&before);
    }

    pub fn redo(&mut self) {
        let before = self.diagram.clone();
        self.history.redo(&mut self.diagram);
        self.follow_step(&before);
    }

    /// A step can be of another page, and then it is the one that is seen.
    fn follow_step(&mut self, before: &Diagram) {
        if before.page_id() == self.diagram.page_id() {
            self.stage.follow_change(before, &self.diagram);
            self.forget_missing();
        } else {
            self.page_views.insert(before.page_id(), self.camera);
            self.arrive_at_page();
        }
    }

    fn forget_missing(&mut self) {
        let diagram = &self.diagram;
        self.selection.retain(|id| diagram.contains(id));
        self.draft = None;
    }

    /// Opens the text of a shape. `typed` replaces the one it had.
    /// Everything is another thing, in one step that can be undone.
    pub fn become_other(&mut self, other: Diagram) {
        self.select([]);
        self.change(None, |diagram| *diagram = other);
        self.stage.clear();
        self.fit_all();
    }

    pub fn start_text(&mut self, id: ObjectId, typed: Option<String>) {
        if self.diagram.shape(id).is_some_and(Shape::is_math) {
            self.select([id]);
            self.open_math();
            return;
        }
        if let Some(shape) = self.diagram.shape(id).filter(|_| !self.diagram.is_locked(id)) {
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

    /// Keeps some code, with its room at the left. The figure grows if it has to.
    pub fn finish_code(&mut self, size: Vec2) {
        let Some(draft) = self.draft.take() else { return };
        self.change(None, |diagram| {
            if let Some(shape) = diagram.shape_mut(draft.id) {
                draft.text.trim_end().clone_into(&mut shape.text);
                let on_grid = |one: f32| (one / YuragiCanvas::SNAP).ceil() * YuragiCanvas::SNAP;
                let size = Vec2::new(on_grid(size.x), on_grid(size.y)).max(shape.frame.size());
                shape.frame = Rect::from_min_size(shape.frame.min, size);
            }
        });
    }

    /// Leaves the text as it was.
    pub fn cancel_text(&mut self) {
        self.draft = None;
    }

    pub fn fit_all(&mut self) {
        // Who looks at a presentation is farther than who draws.
        let most = if self.show.is_some() { YuragiCanvas::ZOOM_SHOWN } else { 1.0 };
        // Also where its parts go in their other states.
        let is_shown = |shape: &&Arc<Shape>| self.player.is_none() || !shape.is_private;
        let shapes = self.diagram.shapes().iter().filter(is_shown);
        let places = shapes.flat_map(|shape| shape.places());
        match places.chain(self.diagram.bounds()).reduce(Rect::union) {
            Some(bounds) => self.camera.glide(|camera| camera.fit_up_to(bounds, most)),
            None => self.camera.glide(Camera::reset_zoom),
        }
    }
}
