use std::f32::consts::TAU;

use egui::vec2;

use super::super::super::models::Pose;

const SHAKES: f32 = 3.0;
const REACH: f32 = 0.3;

/// Trembles wide and tall until it rests.
pub fn pose(done: f32) -> Pose {
    let tremble = (done * SHAKES * TAU).sin() * (1.0 - done).powi(2) * REACH;
    Pose { scale: vec2(1.0 + tremble, 1.0 - tremble), ..Pose::STILL }
}
