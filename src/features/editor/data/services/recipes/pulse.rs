use std::f32::consts::PI;

use egui::Vec2;

use super::super::super::models::Pose;

const GROWS: f32 = 0.18;

/// Grows and goes back, like a heart.
pub fn pose(done: f32) -> Pose {
    Pose { scale: Vec2::splat(1.0 + GROWS * (done * PI).sin()), ..Pose::STILL }
}
