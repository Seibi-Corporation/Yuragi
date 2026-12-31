use std::f32::consts::TAU;

use egui::vec2;

use super::super::super::models::Pose;

/// A card seen from its edge still shows a line.
const THIN: f32 = 0.02;

/// Turns around like a card.
pub fn pose(done: f32) -> Pose {
    Pose { scale: vec2((done * TAU).cos().abs().max(THIN), 1.0), ..Pose::STILL }
}
