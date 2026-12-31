use egui::{Pos2, Rect, pos2};
use serde::{Deserialize, Serialize};

use super::Side;

/// Which way a signal goes through a pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Flow {
    #[default]
    In,
    Out,
}

/// A place on the edge of a shape where connectors arrive or leave.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    /// Never repeats in its shape.
    pub id: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub flow: Flow,
    pub side: Side,
    /// How far along the side, from 0 to 1: to the right, or down.
    pub along: f32,
}

impl Pin {
    #[must_use]
    pub fn place(&self, frame: Rect) -> Pos2 {
        let (x, y) =
            (egui::lerp(frame.x_range(), self.along), egui::lerp(frame.y_range(), self.along));
        match self.side {
            Side::Top => pos2(x, frame.top()),
            Side::Right => pos2(frame.right(), y),
            Side::Bottom => pos2(x, frame.bottom()),
            Side::Left => pos2(frame.left(), y),
        }
    }

    #[must_use]
    pub fn is_right(&self) -> bool {
        (0.0..=1.0).contains(&self.along)
    }
}
