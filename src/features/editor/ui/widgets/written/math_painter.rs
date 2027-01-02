use std::f32::consts::PI;

use egui::epaint::WHITE_UV;
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape as Drawn, Stroke, Vec2};
use kurbo::BezPath;

use super::super::super::super::data::models::{Drawing, FlatDrawing, Math};
use super::super::super::super::data::services::{DrawingMesh, to_path};
use super::super::painters::drawing_painter::{Look, solid};
use crate::core::sheet::{Ink, Way};
use crate::core::theme::{YuragiCanvas, YuragiMotion};

/// Paints a formula sign by sign: whole, while it is written, or while it turns
/// into another one.
pub struct MathPainter<'a> {
    painter: &'a Painter,
    drawing: &'a Drawing,
    math: &'a Math,
    flat: &'a FlatDrawing,
    /// Where it is in the screen.
    frame: Rect,
    look: Look,
}

/// Where a sign starts and ends, in the three lists of a flat drawing.
type Part = [std::ops::Range<usize>; 3];

impl<'a> MathPainter<'a> {
    /// `None` when the drawing is not a formula.
    pub fn of(painter: &'a Painter, drawing: &'a Drawing, frame: Rect, look: Look) -> Option<Self> {
        let (math, flat) = (drawing.math()?, DrawingMesh::of(drawing));
        Some(Self { painter, drawing, math, flat, frame, look })
    }

    /// `change` moves each point of the screen, to turn it or bend it.
    pub fn paint(&self, change: impl Fn(Pos2) -> Pos2) {
        if Way::is_used(self.painter.ctx()) {
            self.paint_way();
            return;
        }
        for (index, part) in self.parts().enumerate() {
            self.sign(&part, |at| change(self.place(at)), |at| self.color(index, at));
        }
    }

    /// As by a hand that goes from sign to sign: the line of each one, and then
    /// its color.
    pub fn write(&self, done: f32) {
        let count = self.flat.signs.len() as f32;
        let [most, signs] = YuragiMotion::WRITTEN;
        // With many signs, the next one starts much before this one ends.
        let late = (signs / (count + 1.0)).min(most);
        let long = (count - 1.0).mul_add(late, 1.0);
        let em = self.frame.height() / self.math.size[1];
        for (index, part) in self.parts().enumerate() {
            let own = done.mul_add(long, -(index as f32 * late)).clamp(0.0, 1.0);
            if own <= 0.0 {
                return;
            }
            let (line, fill) = ((own * 2.0).min(1.0), own.mul_add(2.0, -1.0).max(0.0));
            let fill = (1.0 - (fill * PI).cos()) / 2.0;
            let place = |at| self.place(at);
            if fill > 0.0 {
                self.sign(&part, place, |at| self.color(index, at).gamma_multiply(fill));
            }
            if fill >= 1.0 {
                continue;
            }
            let wide = (em * YuragiCanvas::MATH_PEN).max(1.0) * (1.0 - fill / 2.0);
            let color = self.color(index, Pos2::ZERO).gamma_multiply(1.0 - fill * fill);
            for (points, _) in &self.flat.lines[part[0].clone()] {
                let mut points: Vec<_> = points.iter().map(|at| self.place(*at)).collect();
                points.extend(points.first().copied());
                self.painter.line(until(&points, line), Stroke::new(wide, color));
            }
        }
    }

    /// The signs that both have go to their new place. The rest leave, and the
    /// new ones come.
    pub fn become_other(&self, other: &Self, done: f32) {
        let part = done.clamp(0.0, 1.0);
        let pairs = self.math.shared(other.math);
        let (ours, theirs): (Vec<_>, Vec<_>) = (self.parts().collect(), other.parts().collect());
        let leaves = (1.0 - part * 2.0).max(0.0);
        let comes = part.mul_add(2.0, -1.0).max(0.0);
        let alone = |painter: &Self, parts: &[Part], index: usize, seen: f32| {
            let Some(own) = parts.get(index).filter(|_| seen > 0.0) else { return };
            let middle = painter.place(painter.bounds(own).center());
            let scale = egui::lerp(YuragiCanvas::MATH_AWAY..=1.0, seen);
            let place = |at| middle + (painter.place(at) - middle) * scale;
            painter.sign(own, place, |at| painter.color(index, at).gamma_multiply(seen));
        };
        for index in (0..ours.len()).filter(|one| pairs.iter().all(|(own, _)| own != one)) {
            alone(self, &ours, index, leaves);
        }
        for index in (0..theirs.len()).filter(|one| pairs.iter().all(|(_, own)| own != one)) {
            alone(other, &theirs, index, comes);
        }
        for (one, two) in pairs {
            let (Some(was), Some(now)) = (ours.get(one), theirs.get(two)) else { continue };
            let bounds = other.bounds(now);
            let whole = |painter: &Self, bounds: Rect| {
                Rect::from_min_max(painter.place(bounds.min), painter.place(bounds.max))
            };
            let (from, to) = (whole(self, self.bounds(was)), whole(other, bounds));
            // Around the others, and not over them.
            let way = to.center() - from.center();
            let lift = Vec2::new(way.y, -way.x) * (part * PI).sin() * YuragiCanvas::MATH_ARC;
            let here = from.lerp_towards(&to, done).translate(lift);
            let size = bounds.size().max(Vec2::splat(f32::EPSILON));
            let place = |at: Pos2| here.min + (at - bounds.min) / size * here.size();
            other.sign(now, place, |at| {
                self.color(one, at).lerp_to_gamma(other.color(two, at), part)
            });
        }
    }

    fn place(&self, at: Pos2) -> Pos2 {
        self.frame.min + at.to_vec2() * self.frame.size()
    }

    fn color(&self, sign: usize, at: Pos2) -> Color32 {
        if let Some(own) = self.math.signs.get(sign).and_then(|sign| sign.color) {
            return solid(own);
        }
        let fade = self.look.fade;
        fade.map_or(self.look.fill, |(from, fade)| solid(fade.at(from, at.to_vec2())))
    }

    fn parts(&self) -> impl Iterator<Item = Part> {
        let starts = std::iter::once(&[0, 0, 0]).chain(&self.flat.signs);
        starts.zip(&self.flat.signs).map(|(from, to)| [0, 1, 2].map(|one| from[one]..to[one]))
    }

    fn bounds(&self, [lines, ..]: &Part) -> Rect {
        let lines = self.flat.lines[lines.clone()].iter();
        Rect::from_points(&lines.flat_map(|(line, _)| line.iter().copied()).collect::<Vec<_>>())
    }

    fn sign(
        &self,
        [lines, corners, triangles]: &Part,
        place: impl Fn(Pos2) -> Pos2,
        color: impl Fn(Pos2) -> Color32,
    ) {
        let mut mesh = Mesh::default();
        for at in &self.flat.corners[corners.clone()] {
            mesh.vertices.push(egui::epaint::Vertex {
                pos: place(*at),
                uv: WHITE_UV,
                color: color(*at),
            });
        }
        let first = u32::try_from(corners.start).unwrap_or_default();
        let own = self.flat.triangles[triangles.clone()].iter();
        mesh.indices = own.map(|corner| corner - first).collect();
        if !mesh.is_empty() {
            self.painter.add(mesh);
        }
        // Triangles have hard edges: a thin line makes them soft.
        for (line, _) in &self.flat.lines[lines.clone()] {
            let Some(first) = line.first() else { continue };
            let points: Vec<_> = line.iter().map(|at| place(*at)).collect();
            let edge = Stroke::new(YuragiCanvas::MATH_EDGE, color(*first));
            self.painter.add(Drawn::closed_line(points, edge));
        }
    }

    /// With its real curves, for who writes it in a file.
    fn paint_way(&self) {
        let contours = self.drawing.placed(self.frame);
        let mut rest = contours.iter();
        for (index, sign) in self.math.signs.iter().enumerate() {
            let mut path = BezPath::new();
            rest.by_ref().take(sign.contours).for_each(|contour| path.extend(to_path(contour)));
            let fill = Some(Ink::Flat(self.color(index, Pos2::ZERO)));
            Way { path, fill, line: None, is_round: false }.paint(self.painter);
        }
    }
}

/// The first part of a line, with `done` of its length.
fn until(points: &[Pos2], done: f32) -> Vec<Pos2> {
    let pairs = || points.windows(2).map(|pair| (pair[0], pair[1]));
    let mut left = pairs().map(|(from, to)| from.distance(to)).sum::<f32>() * done;
    let mut line: Vec<_> = points.first().copied().into_iter().collect();
    for (from, to) in pairs() {
        let long = from.distance(to);
        if left <= long {
            line.push(from.lerp(to, left / long.max(f32::EPSILON)));
            break;
        }
        line.push(to);
        left -= long;
    }
    line
}
