use std::f32::consts::TAU;

use egui::vec2;

use super::super::super::models::Pose;

/// Rolls in from the side, one turn.
pub fn pose(done: f32) -> Pose {
    let left = (1.0 - done).powi(2);
    Pose {
        offset: vec2(-left * 2.0, 0.0),
        turn: -left * TAU,
        opacity: (done * 3.0).min(1.0),
        ..Pose::STILL
    }
}
