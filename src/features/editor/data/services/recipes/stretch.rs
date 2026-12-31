use std::f32::consts::TAU;

use egui::vec2;

use super::super::super::models::Pose;

/// Gets long, then wide, and rests.
pub fn pose(done: f32) -> Pose {
    let pull = (done * TAU).sin() * (1.0 - done);
    Pose { scale: vec2(1.0 - pull * 0.35, 1.0 + pull * 0.45), ..Pose::STILL }
}
