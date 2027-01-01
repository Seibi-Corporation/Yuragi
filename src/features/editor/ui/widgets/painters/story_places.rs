use egui::{Rect, pos2, vec2};

use super::super::super::super::data::services::STORY_SIZE;
use crate::core::theme::{YuragiCanvas, YuragiSpacing};

/// Where each part of a story goes in its frame.
pub struct StoryPlaces {
    /// How much larger it is than a new one.
    pub zoom: f32,
    pub name: Rect,
    /// Where the tokens are.
    pub room: Rect,
    pub line: Rect,
    /// Back, play and next.
    pub buttons: [Rect; 3],
}

impl StoryPlaces {
    #[must_use]
    pub fn of(frame: Rect) -> Self {
        let zoom = (frame.size() / egui::Vec2::from(YuragiCanvas::STORY)).min_elem();
        let gap = YuragiSpacing::GAP_8 * zoom;
        let inside = frame.shrink2(vec2(YuragiSpacing::GAP_12 * zoom, gap));
        let down = |from: f32, tall: f32| {
            Rect::from_x_y_ranges(inside.x_range(), from..=from + tall * zoom)
        };
        let name = down(inside.top(), YuragiCanvas::STORY_NAME);
        let side = YuragiCanvas::STORY_BUTTON * zoom;
        let bar = inside.bottom() - side;
        let line = down(bar - gap - YuragiCanvas::STORY_LINE * zoom, YuragiCanvas::STORY_LINE);
        let room = Rect::from_min_max(
            pos2(inside.left(), name.bottom() + gap / 2.0),
            pos2(inside.right(), line.top() - gap / 2.0),
        );
        let fits = (room.size() / egui::Vec2::from(STORY_SIZE)).min_elem();
        let room = Rect::from_center_size(room.center(), egui::Vec2::from(STORY_SIZE) * fits);
        let middle = pos2(inside.center().x, bar + side / 2.0);
        let buttons = [-1.0, 0.0, 1.0].map(|way| {
            let place = middle + vec2(way * (side + gap), 0.0);
            Rect::from_center_size(place, vec2(side, side))
        });
        Self { zoom, name, room, line, buttons }
    }
}
