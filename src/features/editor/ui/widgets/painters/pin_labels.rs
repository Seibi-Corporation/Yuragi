use egui::{Align2, Painter, Rect, Shape as Drawn, Stroke, Vec2, vec2};

use super::super::super::super::data::models::{Chip, Pin, Shape, Side};
use super::chip_painter::ChipPainter;
use crate::core::theme::{YuragiCanvas, YuragiSpacing, YuragiTheme, YuragiTypography};

/// The name of each line of a part, beside where it arrives.
pub struct PinLabels;

impl PinLabels {
    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) {
        let Some(chip) = shape.chip else { return };
        let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
        let line = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5), colors.outline);
        let mut font = YuragiTypography::CAPTION.font();
        font.size *= zoom;
        let is_seen = font.size >= YuragiCanvas::TEXT_VISIBLE;
        for pin in &shape.pins {
            let [_, end] = ChipPainter::leg(shape, pin, frame, zoom);
            if chip.kind.is_flip() && chip.is_turned(pin.id) {
                let radius = YuragiCanvas::CHIP_BUBBLE * zoom;
                painter.circle(end - vec2(radius, 0.0), radius, colors.fill, line);
            }
            if pin.name == Chip::CLOCK_NAME {
                // A small triangle: it looks only at the moment it goes up.
                let size = YuragiCanvas::CHIP_CLOCK * zoom;
                let points =
                    vec![end - vec2(0.0, size), end + vec2(size, 0.0), end + vec2(0.0, size)];
                painter.add(Drawn::line(points, line));
            } else if is_seen && !pin.name.is_empty() {
                let (anchor, away) = if chip.kind.has_parts() { beside(pin) } else { inside(pin) };
                let bubble =
                    if chip.is_turned(pin.id) { YuragiCanvas::CHIP_BUBBLE * 2.0 } else { 0.0 };
                let place = end + (away - vec2(bubble, 0.0)) * zoom;
                painter.text(place, anchor, pin.name.to_uppercase(), font.clone(), colors.text);
            }
        }
    }
}

/// In the body, from the edge.
const fn inside(pin: &Pin) -> (Align2, Vec2) {
    let gap = YuragiSpacing::GAP_4;
    match pin.side {
        Side::Left => (Align2::LEFT_CENTER, vec2(gap, 0.0)),
        Side::Right => (Align2::RIGHT_CENTER, vec2(-gap, 0.0)),
        Side::Bottom => (Align2::CENTER_BOTTOM, vec2(0.0, -gap)),
        Side::Top => (Align2::CENTER_TOP, vec2(0.0, gap)),
    }
}

/// Over the line, in the ones that have no body to write in.
const fn beside(pin: &Pin) -> (Align2, Vec2) {
    let gap = YuragiSpacing::GAP_4;
    match pin.side {
        Side::Left => (Align2::RIGHT_BOTTOM, vec2(-2.0 * gap, 0.0)),
        _ => (Align2::LEFT_BOTTOM, vec2(2.0 * gap, 0.0)),
    }
}
