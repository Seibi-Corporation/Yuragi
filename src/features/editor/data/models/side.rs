use egui::{Pos2, Rect, Vec2};
use serde::{Deserialize, Serialize};

/// A side of a shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

impl Side {
    pub const ALL: [Self; 4] = [Self::Top, Self::Right, Self::Bottom, Self::Left];

    /// The way out of the shape, one pixel long.
    #[must_use]
    pub const fn direction(self) -> Vec2 {
        match self {
            Self::Top => Vec2::UP,
            Self::Right => Vec2::RIGHT,
            Self::Bottom => Vec2::DOWN,
            Self::Left => Vec2::LEFT,
        }
    }

    /// The middle of the side.
    #[must_use]
    pub fn middle(self, frame: Rect) -> Pos2 {
        frame.center() + self.direction() * frame.size() / 2.0
    }

    #[must_use]
    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}
