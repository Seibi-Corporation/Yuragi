use egui::layers::ShapeIdx;
use egui::{Painter, Pos2, Rect, Shape as Drawing, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use crate::core::theme::{
    YuragiBorders, YuragiRadius, YuragiSizes, YuragiSwatch, YuragiSwatchColors, YuragiTheme,
};

/// How a piece looks: a brick with a bump under it that goes into the next
/// one.
pub struct BlockShape {
    back: ShapeIdx,
    bump: ShapeIdx,
}

impl BlockShape {
    /// Keeps the place under what comes next, which says how large it is.
    pub fn begin(ui: &Ui) -> Self {
        Self { back: ui.painter().add(Drawing::Noop), bump: ui.painter().add(Drawing::Noop) }
    }

    pub fn end(self, painter: &Painter, rect: Rect, swatch: YuragiSwatch, is_chosen: bool) {
        let colors = swatch.colors(YuragiTheme::current(painter.ctx()));
        painter.set(self.back, brick(rect, colors, is_chosen));
        painter.set(self.bump, bump(rect.left_bottom(), colors));
    }

    /// The hole at the top, where the bump of the one above goes.
    pub fn joint(painter: &Painter, corner: Pos2, above: YuragiSwatch) {
        painter.add(bump(corner, above.colors(YuragiTheme::current(painter.ctx()))));
    }

    /// The line where a dragged piece will go.
    pub fn target(painter: &Painter, from: Pos2, width: f32, stroke: Stroke) {
        painter.line_segment([from, from + vec2(width, 0.0)], stroke);
    }
}

fn brick(rect: Rect, colors: YuragiSwatchColors, is_chosen: bool) -> Drawing {
    let thick = if is_chosen { YuragiBorders::THICK } else { YuragiBorders::THIN };
    let stroke = Stroke::new(thick, colors.outline);
    let radius = YuragiRadius::CONTROL;
    egui::epaint::RectShape::new(rect, radius, colors.fill, stroke, StrokeKind::Inside).into()
}

fn bump(corner: Pos2, colors: YuragiSwatchColors) -> Drawing {
    let size = Vec2::from(YuragiSizes::BLOCK_BUMP);
    let left = corner.x + size.x;
    let top = corner.y - YuragiBorders::THIN;
    let lean = size.y;
    let points = vec![
        pos2(left, top),
        pos2(left + size.x, top),
        pos2(left + size.x - lean, top + size.y),
        pos2(left + lean, top + size.y),
    ];
    let stroke = Stroke::new(YuragiBorders::THIN, colors.outline);
    let open = [points[0], points[3], points[2], points[1]];
    Drawing::Vec(vec![
        Drawing::convex_polygon(points, colors.fill, Stroke::NONE),
        Drawing::line(open.to_vec(), stroke),
    ])
}
