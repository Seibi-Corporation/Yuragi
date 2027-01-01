use egui::{Align2, Painter, Rect, Stroke};

use super::super::super::super::data::models::{Flow, Shape, ShapeKind, Side};
use crate::core::theme::{YuragiCanvas, YuragiTheme, YuragiTypography};

/// The pins on the edge of a shape: empty when they go in, and full when they
/// go out, with their names inside.
pub struct PinPainter;

impl PinPainter {
    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) {
        // The ones of a chip are the ends of its legs.
        // The ones of a lifeline are only where its messages are.
        let is_hidden = shape.chip.is_some() || shape.kind == ShapeKind::Lifeline;
        if shape.pins.is_empty() || is_hidden {
            return;
        }
        let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
        let stroke = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5), colors.outline);
        let mut font = YuragiTypography::CAPTION.font();
        font.size *= zoom;
        for pin in &shape.pins {
            let place = pin.place(frame);
            let fill = if pin.flow == Flow::In { colors.fill } else { colors.outline };
            painter.circle(place, YuragiCanvas::PIN * zoom, fill, stroke);
            if pin.name.is_empty() || font.size < YuragiCanvas::TEXT_VISIBLE {
                continue;
            }
            let inside = place - pin.side.direction() * YuragiCanvas::PIN_WORDS * zoom;
            let anchor = match pin.side {
                Side::Top => Align2::CENTER_TOP,
                Side::Right => Align2::RIGHT_CENTER,
                Side::Bottom => Align2::CENTER_BOTTOM,
                Side::Left => Align2::LEFT_CENTER,
            };
            painter.text(inside, anchor, &pin.name, font.clone(), colors.text);
        }
    }
}
