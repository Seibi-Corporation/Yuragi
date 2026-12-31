use std::f32::consts::TAU;

use egui::vec2;

use super::super::super::models::Pose;

const SWINGS: f32 = 3.0;
const REACH: f32 = 0.45;

/// Hangs from its top and swings until it rests.
pub fn pose(done: f32) -> Pose {
    let turn = (done * SWINGS * TAU).sin() * (1.0 - done).powf(1.5) * REACH;
    // It turns around its top, so its middle goes along an arc.
    Pose { offset: vec2(-turn.sin(), turn.cos() - 1.0) / 2.0, turn, ..Pose::STILL }
}
