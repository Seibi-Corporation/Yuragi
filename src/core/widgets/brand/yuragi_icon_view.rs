use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2};

use crate::core::theme::{YuragiBorders, YuragiIcon, YuragiIcons};

/// Paints an icon in one color, sharp at any size.
pub struct YuragiIconView;

impl YuragiIconView {
    pub fn paint(painter: &Painter, icon: YuragiIcon, rect: Rect, color: Color32) {
        let scale = rect.width() / YuragiIcons::GRID;
        let place = |(x, y): (f32, f32)| pos2(rect.left() + x * scale, rect.top() + y * scale);
        let stroke = Stroke::new(YuragiBorders::ICON * scale.max(1.0), color);
        for line in icon.lines {
            let points: Vec<Pos2> = line.iter().copied().map(place).collect();
            // egui ends its lines flat: a dot on every point makes them round.
            for point in &points {
                painter.circle_filled(*point, stroke.width / 2.0, color);
            }
            painter.add(Shape::line(points, stroke));
        }
        for (x, y, radius) in icon.circles {
            painter.circle_stroke(place((*x, *y)), radius * scale, stroke);
        }
    }
}
