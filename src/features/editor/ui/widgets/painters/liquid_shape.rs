use egui::{Painter, Pos2, Rect, Vec2};

use super::super::super::super::data::models::Shape;
use super::drawing_painter::DrawingPainter;
use super::photo_painter::PhotoPainter;
use super::shape_painter::ShapePainter;
use crate::core::motion::LiquidNeck;
use crate::core::theme::{YuragiCanvas, YuragiSwatchColors, YuragiTheme};

/// A shape made of liquid: it is in two places, and a neck joins them until it
/// breaks.
pub struct LiquidShape<'a> {
    pub shape: &'a Shape,
    pub zoom: f32,
}

impl LiquidShape<'_> {
    /// Both frames are of the screen.
    pub fn paint(&self, painter: &Painter, one: Rect, other: Rect) {
        let colors = self.shape.swatch.colors(YuragiTheme::current(painter.ctx()));
        let line = YuragiCanvas::OUTLINE * self.zoom.max(0.5);
        let neck = |thick: f32| {
            let (a, b) = (blob(one, other), blob(other, one));
            LiquidNeck::between(a, b, YuragiCanvas::LIQUID_JOIN).map(|neck| (neck, thick))
        };
        // First everything in the color of the outline and a little larger, and
        // then in the color of the fill: what is left is one line around both.
        for (color, thick) in [(colors.outline, 2.0 * line), (colors.fill, 0.0)] {
            let solid = YuragiSwatchColors { fill: color, outline: color, ..colors };
            for frame in [one, other] {
                if frame.width() > 1.0 && frame.height() > 1.0 {
                    let kind = self.shape.kind;
                    let level = self.shape.level;
                    ShapePainter::paint(painter, kind, frame, solid, thick, self.zoom, level);
                }
            }
            if let Some((neck, thick)) = neck(thick) {
                neck.paint(painter, color, thick.max(1.0));
            }
        }
        for frame in [one, other].into_iter().filter(|frame| frame.is_positive()) {
            PhotoPainter::paint(painter, self.shape, frame, self.zoom);
            DrawingPainter::paint(painter, self.shape, frame, self.zoom);
        }
    }
}

/// The largest circle of a frame on the side that looks at the other one.
fn blob(frame: Rect, other: Rect) -> (Pos2, f32) {
    let radius = frame.size().min_elem() / 2.0;
    let room = frame.shrink2(Vec2::splat(radius));
    (room.clamp(other.center()), radius)
}
