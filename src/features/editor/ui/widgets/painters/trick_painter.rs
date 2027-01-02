use egui::epaint::{ClippedShape, Primitive};
use egui::{LayerId, Mesh, Order, Painter, Rect, Stroke};

use super::super::super::super::data::models::{Shape, ShapeKind, Trick, TrickWay};
use super::super::super::super::data::services::{Cells, LinePath, Outline, cut, piece};
use super::super::drawing::canvas_text::paint_text;
use super::super::written::math_painter::MathPainter;
use super::drawing_painter::Look;
use super::mark_painter::MarkPainter;
use super::moving_shape::{look, paint_in};
use super::particle_painter::ParticlePainter;
use crate::core::theme::{YuragiCanvas, YuragiMotion, YuragiTheme};

/// Draws a figure while it does something more than moving.
pub struct TrickPainter<'a> {
    pub painter: &'a Painter,
    pub shape: &'a Shape,
    /// Where it is seen, with its pose.
    pub frame: Rect,
    pub zoom: f32,
}

impl TrickPainter<'_> {
    pub fn paint(&self, trick: Trick) {
        match trick.kind.way() {
            TrickWay::Draw | TrickWay::Write if self.formula(trick.done) => {}
            TrickWay::Draw => self.draw(trick.done),
            TrickWay::Write => self.write(trick.done),
            TrickWay::Pieces => self.pieces(trick),
            TrickWay::Particles | TrickWay::Mark => {
                self.whole(self.painter, true);
                // Over the neighbours, and never over a window.
                let mut over = self.painter.clone();
                over.set_opacity(1.0);
                if over.layer_id().order == Order::Background {
                    over.set_layer_id(LayerId::new(Order::Middle, over.layer_id().id));
                }
                let around = self.around(trick);
                if trick.kind.way() == TrickWay::Particles {
                    ParticlePainter::paint(&over, self.shape, around, trick);
                } else if trick.whole.is_some() {
                    let common = Shape::sample(ShapeKind::Rounded, around, self.shape.swatch);
                    MarkPainter::paint(&over, &common, around, self.zoom, trick);
                } else {
                    MarkPainter::paint(&over, self.shape, around, self.zoom, trick);
                }
            }
        }
    }

    /// Its frame, or the one of all that do it with it.
    fn around(&self, trick: Trick) -> Rect {
        trick.whole.map_or(self.frame, |whole| {
            let center = self.frame.center() + whole.arm * self.zoom;
            Rect::from_center_size(center, whole.size * self.zoom)
        })
    }

    fn whole(&self, painter: &Painter, has_words: bool) {
        paint_in(painter, self.shape, self.frame, self.zoom, has_words);
    }

    /// First its line, as with a pen, and then its color and its words.
    fn draw(&self, done: f32) {
        let [line, fill] = YuragiMotion::DRAWN;
        let outline = Outline::of_shape(self.shape, self.frame, self.zoom);
        let filled = ((done - fill) / (1.0 - fill)).clamp(0.0, 1.0);
        if filled > 0.0 {
            let mut painter = self.painter.clone();
            painter.multiply_opacity(filled);
            self.whole(&painter, true);
        }
        let mut points = outline.points().to_vec();
        points.extend(points.first().copied());
        let long: f32 = points.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        points.reverse();
        let left = (1.0 - (done / line).clamp(0.0, 1.0)) * long;
        let mut path = LinePath::cut(&points, left);
        path.reverse();
        if path.len() < 2 || filled >= 1.0 {
            return;
        }
        let theme = YuragiTheme::current(self.painter.ctx());
        let color = look(self.shape, self.shape.swatch.colors(theme)).outline;
        let wide = YuragiCanvas::OUTLINE * self.zoom.max(0.5);
        let pen = path.last().copied();
        self.painter.line(path, Stroke::new(wide, color));
        if let Some(pen) = pen.filter(|_| left > 0.0) {
            self.painter.circle_filled(pen, wide * YuragiCanvas::PEN_TIP, color);
        }
    }

    /// Written sign by sign. Says if it is a formula.
    fn formula(&self, done: f32) -> bool {
        let look = Look::of(self.shape, self.painter, self.zoom);
        let drawing = self.shape.drawing.as_ref();
        let formula = drawing.and_then(|one| MathPainter::of(self.painter, one, self.frame, look));
        formula.map(|formula| formula.write(done)).is_some()
    }

    /// Its words, one letter after another.
    fn write(&self, done: f32) {
        self.whole(self.painter, false);
        for mut mesh in
            self.meshes(|painter| paint_text(painter, self.shape, self.frame, self.zoom))
        {
            // Each letter is a square, of two triangles.
            const LETTER: usize = 6;
            let letters = mesh.indices.len() / LETTER;
            let shown = (letters as f32 * done).ceil() as usize;
            mesh.indices.truncate(shown * LETTER);
            self.painter.add(mesh);
        }
    }

    /// The figure cut in cells, and each one in its place of this moment.
    fn pieces(&self, trick: Trick) {
        let meshes = self.meshes(|painter| self.whole(painter, true));
        let bounds = meshes.iter().map(Mesh::calc_bounds).reduce(Rect::union);
        let Some(bounds) = bounds.filter(|bounds| bounds.is_finite()) else { return };
        let bounds = bounds.expand(1.0);
        // The pieces of all go away from the same middle.
        let bounds = if trick.whole.is_some() { self.around(trick) } else { bounds };
        let bounds = bounds.expand(YuragiCanvas::OUTLINE * self.zoom);
        let (middle, half) = (bounds.center(), bounds.size() / 2.0);
        let theme = YuragiTheme::current(self.painter.ctx());
        let line = self.shape.swatch.colors(theme).outline;
        for cell in Cells::of(trick.kind, half) {
            let piece = piece(trick, cell, half);
            if piece.opacity <= 0.0 {
                continue;
            }
            for mesh in &meshes {
                let mut part = cut(mesh, middle, &cell);
                for vertex in &mut part.vertices {
                    vertex.pos = middle + piece.at(vertex.pos - middle);
                    let alpha = f32::from(vertex.color.a()) / f32::from(u8::MAX);
                    let loose = piece.loose() * YuragiCanvas::LOOSE;
                    let color = vertex.color.lerp_to_gamma(line.gamma_multiply(alpha), loose);
                    vertex.color = color.gamma_multiply(piece.opacity);
                }
                if !part.is_empty() {
                    self.painter.add(part);
                }
            }
        }
    }

    /// What something draws, as triangles, and without leaving it drawn.
    fn meshes(&self, paint: impl FnOnce(&Painter)) -> Vec<Mesh> {
        let ctx = self.painter.ctx();
        let layer = LayerId::new(Order::Debug, egui::Id::unique("yuragi_trick"));
        let mut painter = self.painter.clone();
        painter.set_layer_id(layer);
        painter.set_clip_rect(Rect::EVERYTHING);
        paint(&painter);
        let drawn: Vec<ClippedShape> = ctx.graphics_mut(|graphics| {
            std::mem::take(graphics.entry(layer)).all_entries().cloned().collect()
        });
        let primitives = ctx.tessellate(drawn, ctx.pixels_per_point());
        let meshes = primitives.into_iter().filter_map(|one| match one.primitive {
            Primitive::Mesh(mesh) => Some(mesh),
            Primitive::Callback(_) | Primitive::Clear(_) => None,
        });
        meshes.filter(|mesh| !mesh.is_empty()).collect()
    }
}
