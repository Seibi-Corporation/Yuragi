//! What goes through the lines and the legs while a circuit is used. It is told
//! with the color, and also with the thickness, with dashes and with numbers.

use egui::{Align2, Color32, Painter, Pos2, Rect, Shape as Drawn, Stroke, vec2};

use super::super::super::super::data::models::{ChipKind, Connector, Reading, Shape};
use super::super::super::super::data::services::Player;
use super::super::super::state::Camera;
use super::super::names::chip_names::short_reading;
use super::chip_painter::ChipPainter;
use super::connector_painter::paint_line;
use super::device_painter::DevicePainter;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiRadius, YuragiSpacing, YuragiTypography,
};

/// The color of a reading, and how thick it is.
fn look(reading: Reading, colors: YuragiColors) -> (Color32, f32) {
    match reading {
        Reading::Value(0) => (colors.text, 1.0),
        Reading::Value(_) => (colors.selection, YuragiCanvas::SIGNAL_LINE),
        Reading::Loose => (colors.muted, 1.0),
        Reading::Fight => (colors.error.text, YuragiCanvas::SIGNAL_LINE),
    }
}

/// A connector of a circuit. Says its color and its number, or
/// nothing if it is not one.
pub fn line(
    painter: &Painter,
    camera: &Camera,
    player: &Player,
    one: &Connector,
    route: &[Pos2],
) -> Option<(Color32, Option<String>)> {
    let from = player.reading(one.from, one.from_pin);
    let (reading, bits) = from.or_else(|| player.reading(one.to, one.to_pin))?;
    let colors = YuragiColors::of(painter.ctx());
    let (color, thick) = look(reading, colors);
    let is_dashed = reading == Reading::Loose;
    let has_arrow = one.to_pin.is_none();
    if is_dashed {
        let points: Vec<_> = route.iter().map(|place| camera.to_screen(*place)).collect();
        let stroke = Stroke::new(YuragiCanvas::CONNECTOR * camera.zoom().max(0.5), color);
        let dash = YuragiSpacing::GAP_4 * camera.zoom().max(0.5);
        painter.extend(Drawn::dashed_line(&points, stroke, dash, dash));
    } else {
        paint_line(painter, camera, route, color, thick, has_arrow);
    }
    // The number goes after all the lines, so none covers it.
    let tells = bits > 1 || reading == Reading::Fight;
    let words = tells.then(|| short_reading(reading, bits));
    Some((color, words))
}

/// Between how many and how many of all.
const OF: char = '/';

/// What a part remembers, as short as it can be painted.
fn kept(player: &Player, shape: &Shape, colors: YuragiColors) -> Option<(String, Color32)> {
    let chip = shape.chip?;
    let keep = player.circuit()?.keeps(shape.id)?;
    let words = match chip.kind {
        // How many of all.
        ChipKind::Fifo | ChipKind::Stack => {
            [keep.cells.len(), chip.ways()].map(|count| count.to_string()).join(&OF.to_string())
        }
        ChipKind::Register | ChipKind::ShiftRegister | ChipKind::Counter => {
            short_reading(keep.value.map_or(Reading::Fight, Reading::Value), chip.bits)
        }
        _ => return None,
    };
    let is_empty = keep.value == Some(0) && keep.cells.is_empty();
    Some((words, if is_empty { colors.border } else { colors.selection }))
}

/// A number over a line.
pub fn tag(painter: &Painter, camera: &Camera, place: Pos2, words: &str, color: Color32) {
    tag_at(painter, camera.to_screen(place), words, color, camera.zoom());
}

fn tag_at(painter: &Painter, place: Pos2, words: &str, color: Color32, zoom: f32) {
    let mut font = YuragiTypography::CAPTION.font();
    font.size *= zoom;
    if font.size < YuragiCanvas::TEXT_VISIBLE {
        return;
    }
    let colors = YuragiColors::of(painter.ctx());
    let words = painter.layout_no_wrap(words.to_owned(), font, colors.text);
    let place = Align2::CENTER_CENTER.anchor_size(place, words.size());
    let card = place.expand2(vec2(YuragiSpacing::GAP_4, 0.0) * zoom);
    let border = Stroke::new(1.0, color);
    let radius = YuragiRadius::CONTROL * zoom / 2.0;
    painter.rect(card, radius, colors.surface, border, egui::StrokeKind::Outside);
    painter.galley(place.min, words, colors.text);
}

/// The legs of a part that carry something, and the number it shows.
pub fn chip(painter: &Painter, player: &Player, shape: &Shape, frame: Rect, zoom: f32) {
    let Some(chip) = shape.chip else { return };
    let colors = YuragiColors::of(painter.ctx());
    for pin in &shape.pins {
        let Some((reading, _)) = player.reading(shape.id, Some(pin.id)) else { continue };
        if matches!(reading, Reading::Value(0) | Reading::Loose) {
            continue;
        }
        let (color, thick) = look(reading, colors);
        let stroke = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5) * thick, color);
        let leg = ChipPainter::leg(shape, pin, frame, zoom);
        painter.line_segment(leg, stroke);
        painter.circle_filled(leg[0], YuragiCanvas::PIN * zoom, color);
    }
    DevicePainter::paint(painter, Some(player), shape, frame, zoom);
    let body = ChipPainter::body(shape, frame, zoom);
    if chip.kind == ChipKind::Probe
        && let Some((reading, bits)) = player.reading(shape.id, Some(1))
    {
        let words = short_reading(reading, bits);
        let own = shape.swatch.colors(crate::core::theme::YuragiTheme::current(painter.ctx()));
        ChipPainter::words(painter, body, &words, own.text, zoom);
    }
    if let Some((words, color)) = kept(player, shape, colors) {
        tag_at(painter, body.center_bottom(), &words, color, zoom);
    }
    let is_down = player.circuit().is_some_and(|circuit| circuit.is_pressed(shape.id));
    if chip.kind == ChipKind::Push && is_down {
        let radius = body.height() * YuragiCanvas::PUSH_DOWN;
        painter.circle_filled(body.center(), radius, colors.selection);
    }
}
