//! A shape at any moment: at rest, in an animation, or turning into another.

use egui::epaint::TextShape;
use egui::{Align2, Color32, Mesh, Painter, Pos2, Rect, Shape as Drawing, Stroke, Vec2};

use super::super::super::data::models::{Pose, Shape, ShapeKind};
use super::super::super::data::services::Outline;
use super::super::state::{Camera, Moment, Stage};
use super::canvas_text::{lay_out, paint_text};
use super::liquid_shape::LiquidShape;
use super::shape_painter::ShapePainter;
use crate::core::motion::SoftBody;
use crate::core::theme::{YuragiCanvas, YuragiSwatchColors, YuragiTheme};

pub fn paint_moving(
    painter: &Painter,
    shape: &Shape,
    camera: &Camera,
    stage: &Stage,
    has_words: bool,
) {
    let frame = camera.rect_to_screen(stage.frame(shape));
    let zoom = camera.zoom();
    match stage.moment(shape.id) {
        None => paint_in(painter, shape, frame, zoom, has_words),
        Some(Moment::Soft(body)) => paint_soft(painter, shape, frame, zoom, body, has_words),
        Some(Moment::Pose(pose)) => paint_pose(painter, shape, frame, zoom, pose),
        Some(Moment::Morph { was, done }) => {
            paint_morph(painter, was, shape, camera, done);
        }
        Some(Moment::Split { from, done }) => {
            let from = camera.rect_to_screen(from);
            let here =
                Rect::from_center_size(from.center().lerp(frame.center(), done), frame.size());
            let grown = here.scale_from_center(egui::lerp(
                YuragiCanvas::LIQUID_DROP..=1.0,
                done.clamp(0.0, 1.0),
            ));
            LiquidShape { shape, zoom }.paint(painter, from, grown);
            if done > 0.5 {
                paint_text(painter, shape, grown, zoom);
            }
        }
    }
}

/// A shape that is not in the diagram any more, on its way out.
pub fn paint_leaving(painter: &Painter, shape: &Shape, camera: &Camera, done: f32) {
    let scale = Vec2::splat(egui::lerp(1.0..=YuragiCanvas::LIQUID_DROP, done));
    let pose = Pose { scale, opacity: 1.0 - done, ..Pose::STILL };
    paint_pose(painter, shape, camera.rect_to_screen(shape.frame), camera.zoom(), pose);
}

/// A shape in a frame of the screen.
fn paint_in(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32, has_words: bool) {
    let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
    let outline = YuragiCanvas::OUTLINE * zoom.max(0.5);
    ShapePainter::paint(painter, shape.kind, frame, colors, outline, zoom, shape.level);
    if has_words {
        paint_text(painter, shape, frame, zoom);
    }
}

/// Out of shape by a movement. The words stay straight, to be read.
fn paint_soft(
    painter: &Painter,
    shape: &Shape,
    frame: Rect,
    zoom: f32,
    body: SoftBody,
    has_words: bool,
) {
    let center = frame.center();
    if !Outline::is_whole(shape.kind) {
        // A part has knobs and lids inside, which cannot lean.
        let here = Rect::from_center_size(center, frame.size() * body.scale());
        paint_in(painter, shape, here, zoom, has_words);
        return;
    }
    let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
    let stroke = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5), colors.outline);
    let outline = Outline::of(shape.kind, frame, zoom);
    let outline = outline.each(|point| center + body.moved(point - center));
    paint_outline(painter, &outline, colors.fill, stroke);
    if has_words {
        paint_text(painter, shape, frame, zoom);
    }
}

/// A shape in a pose. `frame` is where it rests, in the screen.
pub fn paint_pose(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32, pose: Pose) {
    let mut painter = painter.clone();
    painter.multiply_opacity(pose.opacity);
    let size = frame.size() * pose.scale;
    let center = frame.center() + pose.offset * frame.size();
    let moved = Rect::from_center_size(center, size);
    if pose.turn.abs() < f32::EPSILON {
        paint_in(&painter, shape, moved, zoom * pose.scale.min_elem(), true);
        return;
    }
    let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
    let stroke = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5), colors.outline);
    if shape.kind != ShapeKind::Text {
        let outline = Outline::of(shape.kind, moved, zoom).turned(center, pose.turn);
        paint_outline(&painter, &outline, colors.fill, stroke);
    }
    if !shape.text.is_empty() {
        let galley = lay_out(&painter, shape, &shape.text, zoom);
        // The words turn around the middle of the shape, as if printed on it.
        let corner = Align2::CENTER_CENTER.anchor_size(Pos2::ZERO, galley.size()).min;
        let corner = Vec2::new(0.0, corner.y);
        let place = center + egui::emath::Rot2::from_angle(pose.turn) * corner;
        painter.add(TextShape::new(place, galley, colors.text).with_angle(pose.turn));
    }
}

fn paint_morph(painter: &Painter, was: &Shape, now: &Shape, camera: &Camera, done: f32) {
    let theme = YuragiTheme::current(painter.ctx());
    let (old, new) = (was.swatch.colors(theme), now.swatch.colors(theme));
    // A curve can go past the end; the colors cannot.
    let part = done.clamp(0.0, 1.0);
    let mix = |from: Color32, to: Color32| from.lerp_to_gamma(to, part);
    let colors = YuragiSwatchColors {
        fill: mix(old.fill, new.fill),
        outline: mix(old.outline, new.outline),
        ..new
    };
    let zoom = camera.zoom();
    let frames = [was.frame, now.frame].map(|frame| camera.rect_to_screen(frame));
    let outline = Outline::of(was.kind, frames[0], zoom)
        .toward(&Outline::of(now.kind, frames[1], zoom), done);
    let stroke = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5), colors.outline);
    paint_outline(painter, &outline, colors.fill, stroke);
    // The old words leave before the new ones come.
    let here =
        Rect::from_center_size(frames[0].center().lerp(frames[1].center(), done), frames[1].size());
    let (shape, opacity) =
        if part < 0.5 { (was, 1.0 - 2.0 * part) } else { (now, 2.0 * part - 1.0) };
    let mut painter = painter.clone();
    painter.multiply_opacity(opacity);
    paint_text(&painter, shape, here, zoom);
}

/// Fills from the middle, because half way between two figures it can have
/// corners that go in.
fn paint_outline(painter: &Painter, outline: &Outline, fill: Color32, stroke: Stroke) {
    let points = outline.points();
    let Some(first) = points.first() else { return };
    let bounds = points.iter().fold(Rect::from_pos(*first), |mut bounds, point| {
        bounds.extend_with(*point);
        bounds
    });
    let mut mesh = Mesh::default();
    mesh.colored_vertex(bounds.center(), fill);
    let mut last = 0;
    for point in points {
        mesh.colored_vertex(*point, fill);
        if last > 0 {
            mesh.add_triangle(0, last, last + 1);
        }
        last += 1;
    }
    mesh.add_triangle(0, last, 1);
    painter.add(mesh);
    painter.add(Drawing::closed_line(points.to_vec(), stroke));
}
