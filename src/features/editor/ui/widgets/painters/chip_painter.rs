use egui::{Align2, Color32, Painter, Pos2, Rect, Stroke, pos2, vec2};

use super::super::super::super::data::models::{Chip, ChipKind, Pin, Shape, ShapeKind, Side};
use super::super::super::super::data::services::ChipSymbol;
use super::device_painter::DevicePainter;
use super::drawing_painter::{DrawingPainter, Look};
use super::pin_labels::PinLabels;
use crate::core::theme::{YuragiCanvas, YuragiTheme, YuragiTypography};

/// Paints the parts that work with signals, with the shape each one has in the
/// books.
pub struct ChipPainter;

impl ChipPainter {
    /// Does nothing when the shape is not one.
    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) {
        let Some(chip) = shape.chip else { return };
        let Some(symbol) = ChipSymbol::of(&chip) else { return };
        let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
        let line = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5), colors.outline);
        for pin in &shape.pins {
            painter.line_segment(Self::leg(shape, pin, frame, zoom), line);
        }
        let body = Self::body(shape, frame, zoom);
        // The body and what goes over it, as two drawings in the same place.
        let mut part = Shape::sample(ShapeKind::Drawing, body, shape.swatch);
        part.drawing = Some(symbol.body.clone());
        DrawingPainter::paint_with(
            painter,
            &part,
            body,
            Look { fill: colors.fill, line, fade: None },
            |at| at,
        );
        part.drawing = Some(symbol.lines.clone());
        let look = Look { fill: Color32::TRANSPARENT, line, fade: None };
        DrawingPainter::paint_with(painter, &part, body, look, |at| at);
        if chip.kind.negates() {
            let radius = YuragiCanvas::CHIP_BUBBLE * zoom;
            let middle = body.right_center() + vec2(radius, 0.0);
            painter.circle(middle, radius, colors.fill, line);
        }
        let words =
            if chip.kind == ChipKind::Constant { &chip.value.to_string() } else { symbol.sign };
        // Beside the hollow back of a gate, and not over it.
        let hollow = ChipSymbol::hollow((!chip.is_box).then_some(chip.kind), 0.5);
        let mut room = body;
        room.min.x += hollow * body.width() * 2.0;
        if chip.kind.is_card() {
            room.max.y = room.min.y + YuragiCanvas::CHIP_HEADER * zoom;
        }
        Self::words(painter, room, &shown(&chip, words), colors.text, zoom);
        PinLabels::paint(painter, shape, frame, zoom);
        DevicePainter::paint(painter, None, shape, frame, zoom);
    }

    /// Some letters in the middle of the body.
    pub fn words(painter: &Painter, body: Rect, words: &str, color: Color32, zoom: f32) {
        let mut font = YuragiTypography::LABEL.font();
        font.size *= zoom;
        if words.is_empty() || font.size < YuragiCanvas::TEXT_VISIBLE {
            return;
        }
        painter.text(body.center(), Align2::CENTER_CENTER, words, font, color);
    }

    /// What is left of the frame without the legs and the bubble.
    #[must_use]
    pub fn body(shape: &Shape, frame: Rect, zoom: f32) -> Rect {
        let Some(chip) = shape.chip else { return frame };
        let leg = (YuragiCanvas::CHIP_LEG * zoom).min(frame.width() * YuragiCanvas::CHIP_LEG_MOST);
        let mut body = frame;
        for pin in &shape.pins {
            match pin.side {
                Side::Left => body.min.x = frame.min.x + leg,
                Side::Right => body.max.x = frame.max.x - leg,
                Side::Bottom if chip.kind == ChipKind::Transceiver => {
                    body.max.y = frame.max.y - leg;
                }
                Side::Top | Side::Bottom => {}
            }
        }
        if chip.kind.negates() {
            body.max.x -= 2.0 * YuragiCanvas::CHIP_BUBBLE * zoom;
        }
        body
    }

    /// The line from a pin to the body.
    #[must_use]
    pub fn leg(shape: &Shape, pin: &Pin, frame: Rect, zoom: f32) -> [Pos2; 2] {
        let place = pin.place(frame);
        let body = Self::body(shape, frame, zoom);
        let kind = shape.chip.map(|chip| chip.kind);
        let end = match pin.side {
            // The parts of a bus go all the way to its bar.
            Side::Right if kind == Some(ChipKind::Splitter) => pos2(body.left(), place.y),
            Side::Left if kind == Some(ChipKind::Joiner) => pos2(body.right(), place.y),
            Side::Left => {
                let is_box = shape.chip.is_some_and(|chip| chip.is_box);
                let deep = if is_box { 0.0 } else { ChipSymbol::hollow(kind, pin.along) };
                pos2(body.left() + deep * body.width(), place.y)
            }
            Side::Right => {
                // The one that turns the signal around, or its opposite output.
                let negates = shape.chip.is_some_and(|chip| chip.is_turned(pin.id));
                let bubble = if negates { 2.0 * YuragiCanvas::CHIP_BUBBLE * zoom } else { 0.0 };
                pos2(body.right() + bubble, place.y)
            }
            Side::Bottom if let Some(kind) = kind => {
                let along = (place.x - body.left()) / body.width();
                pos2(place.x, body.bottom() - ChipSymbol::slope(kind, along) * body.height())
            }
            Side::Top | Side::Bottom => place,
        };
        [place, end]
    }
}

/// The signs with letters go in capitals, as every book writes them. The ones
/// with a letter that is a number of the norm stay.
fn shown(chip: &Chip, words: &str) -> String {
    if chip.kind.has_inputs() { words.to_owned() } else { words.to_uppercase() }
}
