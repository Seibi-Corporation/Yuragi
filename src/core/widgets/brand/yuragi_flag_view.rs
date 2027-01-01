use std::f32::consts::{PI, TAU};

use egui::{Color32, Painter, Rect, Shape, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::core::theme::{YuragiBorders, YuragiFlag, YuragiFlagPart};

/// Paints a flag in the middle of a place, sharp at any size.
pub struct YuragiFlagView;

impl YuragiFlagView {
    /// `border` is a line around it: a white flag would be lost over white.
    pub fn paint(painter: &Painter, flag: YuragiFlag, place: Rect, border: Color32) {
        let scale = (place.width() / YuragiFlag::WIDE).min(place.height() / YuragiFlag::TALL);
        let size = vec2(YuragiFlag::WIDE, YuragiFlag::TALL) * scale;
        let whole = Rect::from_center_size(place.center(), size);
        let at = |x: f32, y: f32| whole.min + vec2(x, y) * scale;
        for part in flag.0 {
            match *part {
                YuragiFlagPart::Band([left, top, right, bottom], color) => {
                    let band = Rect::from_min_max(at(left, top), at(right, bottom));
                    painter.rect_filled(band, 0.0, color);
                }
                YuragiFlagPart::Disc([x, y, radius], color) => {
                    painter.circle_filled(at(x, y), radius * scale, color);
                }
                YuragiFlagPart::Shape(corners, color) => {
                    let corners = corners.iter().map(|(x, y)| at(*x, *y)).collect();
                    painter.add(Shape::convex_polygon(corners, color, Stroke::NONE));
                }
                YuragiFlagPart::Star([x, y, radius], color) => {
                    star(painter, [x, y, radius], color, &at);
                }
            }
        }
        let line = Stroke::new(YuragiBorders::THIN, border);
        painter.rect_stroke(whole, 0.0, line, StrokeKind::Outside);
    }
}

/// Its five points, each one from the middle: together they are not convex.
fn star(
    painter: &Painter,
    [x, y, radius]: [f32; 3],
    color: Color32,
    at: &impl Fn(f32, f32) -> egui::Pos2,
) {
    const POINTS: u8 = 5;
    let inside = radius * YuragiFlag::STAR_INSIDE;
    let middle = pos2(x, y);
    let turned = |turn: f32, far: f32| {
        let place = middle + Vec2::angled(turn - PI / 2.0) * far;
        at(place.x, place.y)
    };
    for point in 0..POINTS {
        let turn = TAU * f32::from(point) / f32::from(POINTS);
        let half = PI / f32::from(POINTS);
        let corners = vec![
            at(x, y),
            turned(turn - half, inside),
            turned(turn, radius),
            turned(turn + half, inside),
        ];
        painter.add(Shape::convex_polygon(corners, color, Stroke::NONE));
    }
}
