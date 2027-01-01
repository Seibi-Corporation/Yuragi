use egui::{Painter, Rect};

use super::super::super::super::data::models::{Shape, ShapeKind};
use super::super::super::state::{Camera, Stage};
use super::moving_shape::paint_in;

/// A shape between two states that cannot bend from one to the other: it comes,
/// it goes, or it has a drawing that only changes its color.
pub struct FadingShape<'a> {
    pub painter: &'a Painter,
    pub camera: &'a Camera,
    pub stage: &'a Stage,
}

impl FadingShape<'_> {
    #[must_use]
    pub const fn fades(was: &Shape, now: &Shape) -> bool {
        let are_words = matches!((was.kind, now.kind), (ShapeKind::Text, ShapeKind::Text));
        was.is_away() || now.is_away() || are_words || (was.tech.is_some() && now.tech.is_some())
    }

    pub fn paint(&self, was: &Shape, now: &Shape, done: f32) {
        // A curve can go past the end; what is seen of it cannot.
        let part = done.clamp(0.0, 1.0);
        let seen = egui::lerp(self.stage.part_of(was)..=self.stage.part_of(now), part);
        if seen <= 0.0 {
            return;
        }
        if was.is_away() != now.is_away() {
            // Where it is there, and a little smaller while it is less there.
            let (shape, there) = if now.is_away() { (was, 1.0 - part) } else { (now, part) };
            let frame = self.camera.rect_to_screen(shape.frame);
            let grown = f32::midpoint(1.0, there);
            self.one(shape, frame.scale_from_center(grown), grown, seen);
            return;
        }
        let frames = [was.frame, now.frame].map(|frame| self.camera.rect_to_screen(frame));
        let frame = frames[0].lerp_towards(&frames[1], done);
        if now.kind == ShapeKind::Text && was.text != now.text {
            // The old words leave before the new ones come.
            let (shape, there) =
                if part < 0.5 { (was, 1.0 - 2.0 * part) } else { (now, 2.0 * part - 1.0) };
            self.one(shape, frame, 1.0, seen * there);
        } else if was.swatch != now.swatch || was.tech != now.tech {
            self.one(was, frame, 1.0, seen);
            self.one(now, frame, 1.0, seen * part);
        } else {
            self.one(now, frame, 1.0, seen);
        }
    }

    fn one(&self, shape: &Shape, frame: Rect, grown: f32, seen: f32) {
        let mut painter = self.painter.clone();
        painter.multiply_opacity(seen);
        paint_in(&painter, shape, frame, self.camera.zoom() * grown, true);
    }
}
