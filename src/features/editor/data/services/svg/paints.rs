use egui::Color32;

use super::super::super::models::{Paint, Shape};
use crate::core::theme::{YuragiCanvas, YuragiTheme};

/// The colors of a figure as they are seen: its own, or the ones of the palette
/// in this theme.
#[must_use]
pub fn seen_paint(shape: &Shape, theme: YuragiTheme) -> Paint {
    let colors = shape.swatch.colors(theme);
    let of = |was: Option<[u8; 4]>, color: Color32| was.map(|_| color.to_array());
    match shape.drawing.as_ref().and_then(|drawing| drawing.paint()) {
        None => Paint {
            fill: Some(colors.fill.to_array()),
            line: Some(colors.outline.to_array()),
            width: YuragiCanvas::OUTLINE,
            ..Paint::default()
        },
        Some(paint) if paint.follows_palette => Paint {
            // One that is only a fill has the color that is seen best.
            fill: of(paint.fill, if paint.line.is_some() { colors.fill } else { colors.outline }),
            line: of(paint.line, colors.outline),
            width: paint.width,
            ..Paint::default()
        },
        Some(paint) => paint,
    }
}
