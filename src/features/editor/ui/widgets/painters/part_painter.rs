//! The parts that answer. On and off differ in their drawing and not only in
//! their color.

use egui::{Color32, Painter, Rect, Shape as Drawing, Stroke, StrokeKind, Vec2, pos2, vec2};

use super::super::super::super::data::models::Shape;
use crate::core::theme::{YuragiCanvas, YuragiRadius, YuragiSwatchColors};

/// The rays of a lamp.
const RAYS: u8 = 8;

/// A shape whose fill and outline are the same, as the one of ink.
fn is_solid(colors: YuragiSwatchColors) -> bool {
    colors.fill == colors.outline
}

/// What is seen over the fill.
fn mark(colors: YuragiSwatchColors) -> Color32 {
    if is_solid(colors) { colors.text } else { colors.outline }
}

/// A knob that goes from left to right.
pub fn switch(
    painter: &Painter,
    frame: Rect,
    colors: YuragiSwatchColors,
    stroke: Stroke,
    level: f32,
) {
    let height = frame.height().min(frame.width() / 2.0);
    let track = Rect::from_center_size(frame.center(), vec2(height * 2.0, height));
    let along = level / Shape::FULL;
    let radius = height / 2.0;
    let is_on = along > 0.5;
    let fill = if is_on { colors.outline } else { colors.fill };
    painter.rect(track, radius, fill, stroke, StrokeKind::Middle);
    let left = track.left() + radius;
    let knob = pos2(egui::lerp(left..=track.right() - radius, along), track.center().y);
    let color = if is_on && !is_solid(colors) { colors.fill } else { mark(colors) };
    painter.circle_filled(knob, radius - YuragiCanvas::KNOB_GAP * stroke.width, color);
}

pub fn button(
    painter: &Painter,
    frame: Rect,
    colors: YuragiSwatchColors,
    stroke: Stroke,
    zoom: f32,
) {
    let radius = YuragiRadius::PANEL * zoom;
    let depth = frame.height() / f32::from(10_u8);
    // The edge below says that it goes down when it is pressed.
    painter.rect(frame, radius, colors.outline, stroke, StrokeKind::Middle);
    let mut top = frame;
    top.max.y -= depth;
    painter.rect(top, radius, colors.fill, stroke, StrokeKind::Middle);
}

pub fn slider(
    painter: &Painter,
    frame: Rect,
    colors: YuragiSwatchColors,
    stroke: Stroke,
    level: f32,
) {
    let radius = knob_radius(frame);
    let (left, right) = (frame.left() + radius, frame.right() - radius);
    let knob = pos2(egui::lerp(left..=right, level / Shape::FULL), frame.center().y);
    let thin = Stroke::new(stroke.width * 2.0, colors.outline);
    painter.line_segment([pos2(left, knob.y), pos2(right, knob.y)], thin);
    let thick = Stroke::new(stroke.width * f32::from(4_u8), colors.outline);
    painter.line_segment([pos2(left, knob.y), knob], thick);
    // Solid ones get a ring inside, or the knob would be a blot on the line.
    painter.circle(knob, radius - stroke.width, colors.fill, stroke);
    if is_solid(colors) {
        painter.circle_filled(knob, radius / 2.0, colors.text);
    }
}

/// The knob of a slider, which also says where its ends are.
pub fn knob_radius(frame: Rect) -> f32 {
    frame.height().min(frame.width()) / 2.0
}

/// A bulb that fills with light, and rays that grow with it.
pub fn lamp(
    painter: &Painter,
    frame: Rect,
    colors: YuragiSwatchColors,
    stroke: Stroke,
    level: f32,
) {
    let light = level / Shape::FULL;
    let whole = frame.size().min_elem() / 2.0;
    let bulb = whole * 0.5;
    let center = frame.center();
    let fill = colors.fill.lerp_to_gamma(colors.glow, light);
    painter.circle(center, bulb, fill, stroke);
    if light > 0.0 {
        for ray in 0..RAYS {
            let angle = std::f32::consts::TAU * f32::from(ray) / f32::from(RAYS);
            let way = Vec2::angled(angle);
            let start = bulb + stroke.width * YuragiCanvas::KNOB_GAP;
            let end = egui::lerp(start..=whole, light);
            let line = Stroke::new(stroke.width * 2.0, colors.outline);
            painter.line_segment([center + way * start, center + way * end], line);
        }
    } else {
        // The filament of a bulb that is off.
        let size = bulb / 2.0;
        let points = [(-1.0, 1.0), (-0.5, -0.5), (0.0, 0.5), (0.5, -0.5), (1.0, 1.0)];
        let line = points.map(|(x, y)| center + vec2(x, y) * size).to_vec();
        painter.add(Drawing::line(line, Stroke::new(stroke.width, mark(colors))));
    }
}

/// A bar that fills from the left.
pub fn meter(
    painter: &Painter,
    frame: Rect,
    colors: YuragiSwatchColors,
    stroke: Stroke,
    level: f32,
) {
    let radius = frame.height() / f32::from(4_u8);
    painter.rect(frame, radius, colors.fill, stroke, StrokeKind::Middle);
    let mut full = frame.shrink(2.0 * stroke.width);
    full.set_width(full.width() * level / Shape::FULL);
    if level > 0.0 {
        painter.rect_filled(full, radius - stroke.width, mark(colors));
    }
}
