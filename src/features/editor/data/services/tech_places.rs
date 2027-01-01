use egui::{Rect, Vec2, vec2};

use super::super::models::Tech;
use crate::core::theme::YuragiCanvas;

/// Where the drawing of a technology and its name go in its frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TechPlaces {
    pub drawing: Rect,
    pub name: Rect,
}

impl TechPlaces {
    #[must_use]
    pub fn of(tech: &Tech, frame: Rect) -> Self {
        // In a box there is room around it.
        let margin = if tech.has_card { YuragiCanvas::TECH_MARGIN } else { 0.0 };
        let inside = frame.shrink2(frame.size() * margin);
        let edge = egui::lerp(inside.y_range(), YuragiCanvas::THING_TALL);
        let mut drawing = inside.with_max_y(edge);
        if tech.thing.is_none() {
            // What goes around a logo needs its room.
            drawing = drawing.shrink(drawing.height() * YuragiCanvas::LOGO_ROOM);
        }
        Self { drawing, name: inside.with_min_y(edge) }
    }

    /// Where the lines arrive: to the sides of the drawing.
    #[must_use]
    pub fn joined(tech: &Tech, frame: Rect) -> Rect {
        if tech.has_card {
            return frame;
        }
        let room = Self::of(tech, frame).drawing;
        // The logos are as wide as they are tall.
        let wide = if tech.thing.is_some() { YuragiCanvas::THING_WIDE } else { 1.0 };
        let wide = (room.height() * wide).min(room.width());
        Rect::from_center_size(room.center(), vec2(wide, room.height()))
    }

    /// A picture of this size, as large as it fits.
    #[must_use]
    pub fn fit(room: Rect, size: Vec2) -> Rect {
        let scale = (room.size() / size.max(Vec2::splat(1.0))).min_elem();
        Rect::from_center_size(room.center(), size * scale)
    }
}
