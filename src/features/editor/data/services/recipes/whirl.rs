use std::f32::consts::TAU;

use egui::{Vec2, vec2};

use super::super::super::models::Pose;

/// Comes in along a spiral that closes.
pub fn pose(done: f32) -> Pose {
    let left = 1.0 - done;
    let angle = left * TAU;
    Pose {
        offset: vec2(angle.cos(), angle.sin()) * left * left * 1.4,
        scale: Vec2::splat(1.0 - left * left * 0.8),
        turn: -left * left * TAU,
        opacity: (done * 3.0).min(1.0),
        ..Pose::STILL
    }
}
