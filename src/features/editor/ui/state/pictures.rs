//! Photos on their way to the canvas. They are read apart, so a large one does
//! not stop what moves.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use egui::{Context, Pos2, Rect, Vec2};

use super::super::super::data::models::{ObjectId, Picture, Plan, Shape, ShapeKind};
use super::super::super::data::services::{Brought, PictureSource, Sections, Snapping};
use super::EditorState;
use crate::core::errors::Failure;
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

type Reading = Receiver<Result<Brought, Failure>>;

/// The photos that are being read, and the wish to choose one.
#[derive(Debug, Default)]
pub struct Arrivals {
    arriving: Vec<(Option<Pos2>, Reading)>,
    is_wanted: bool,
}

impl Arrivals {
    /// A person wants to choose a photo.
    pub const fn want(&mut self) {
        self.is_wanted = true;
    }

    /// Says it once, to who opens the window of files.
    pub fn take_wish(&mut self) -> bool {
        std::mem::take(&mut self.is_wanted)
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.arriving.is_empty()
    }

    /// `place` is a point of the diagram, or the middle of the view.
    pub fn bring(&mut self, ctx: &Context, source: PictureSource, place: Option<Pos2>) {
        let (sender, receiver) = channel();
        self.arriving.push((place, receiver));
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            // It only fails when the diagram was closed: nobody waits for it.
            let _ = sender.send(source.read());
            ctx.request_repaint();
        });
    }
}

impl EditorState {
    /// Puts on the canvas the photos that are ready. Says what went wrong.
    pub fn receive_pictures(&mut self) -> Option<Failure> {
        let mut failure = None;
        let mut ready = Vec::new();
        self.arrivals.arriving.retain(|(place, receiver)| match receiver.try_recv() {
            Err(TryRecvError::Empty) => true,
            Err(TryRecvError::Disconnected) => false,
            Ok(Ok(brought)) => {
                ready.push((*place, brought));
                false
            }
            Ok(Err(wrong)) => {
                failure = Some(wrong);
                false
            }
        });
        for (place, brought) in ready {
            let place = place.unwrap_or_else(|| self.camera.center());
            match brought {
                Brought::Picture(picture) => {
                    self.add_picture(picture, place);
                }
                Brought::Parts(parts) => self.add_widget(&parts, place),
            }
        }
        failure
    }

    /// A shape with words, as large as they need.
    pub fn add_filled(&mut self, kind: ShapeKind, words: String, center: Pos2) -> ObjectId {
        let size = kind.size();
        let size = if kind.has_sections() {
            size.max(egui::vec2(Sections::width(&words), Sections::height(&words)))
        } else {
            size
        };
        let corner = {
            let corner = center - size / 2.0;
            Pos2::new(Snapping::on_grid(corner.x), Snapping::on_grid(corner.y))
        };
        let id = self.change(None, |diagram| {
            let frame = Rect::from_min_size(corner, size);
            let id = diagram.add(kind, frame, YuragiSwatch::default());
            if let Some(shape) = diagram.shape_mut(id) {
                if kind == ShapeKind::Plan {
                    shape.level = Shape::FULL;
                    shape.plan = Some(Plan::of(&words));
                } else {
                    shape.text = words;
                }
            }
            if kind.is_lane() {
                diagram.send_to_back(&[id]);
            }
            id
        });
        self.select([id]);
        id
    }

    /// Words from another program, as a text in the middle of the view.
    pub fn add_words(&mut self, words: &str) {
        let place = self.camera.center();
        let id = self.add_shape(ShapeKind::Text, place);
        self.start_text(id, Some(words.trim().to_owned()));
        self.finish_text(0.0);
        self.select([id]);
    }

    /// Adds a photo around a point, with its own proportions, and selects it.
    pub fn add_picture(&mut self, picture: Picture, center: Pos2) -> ObjectId {
        let wide = picture.proportion();
        let size = Vec2::new(wide.min(1.0), 1.0 / wide.max(1.0)) * YuragiCanvas::PICTURE;
        let size = size.max(Vec2::splat(YuragiCanvas::SHAPE_MIN));
        let corner = center - size / 2.0;
        let corner = Pos2::new(Snapping::on_grid(corner.x), Snapping::on_grid(corner.y));
        let frame = self.free_place(Rect::from_min_size(corner, size), None);
        let id = self.change(None, |diagram| {
            let id = diagram.add(ShapeKind::Picture, frame, YuragiSwatch::default());
            if let Some(shape) = diagram.shape_mut(id) {
                shape.picture = Some(picture);
            }
            id
        });
        self.select([id]);
        // It can be larger than the place where it fell.
        self.camera.glide(|camera| camera.reveal(frame));
        id
    }

    /// Cuts a photo with the figure of another shape.
    pub fn set_cut(&mut self, id: ObjectId, kind: ShapeKind) {
        self.change(None, |diagram| {
            let shape = diagram.shape_mut(id).filter(|shape| shape.picture.is_some());
            if let Some(shape) = shape {
                shape.kind = kind;
            }
        });
    }
}
