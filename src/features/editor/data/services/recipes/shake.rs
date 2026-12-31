use std::f32::consts::TAU;

use egui::vec2;

use super::super::super::models::Pose;

const TURNS: f32 = 4.0;
/// As a part of its width.
const REACH: f32 = 0.12;

/// Says no with its head.
pub fn pose(done: f32) -> Pose {
    Pose { offset: vec2(REACH * (done * TURNS * TAU).sin() * (1.0 - done), 0.0), ..Pose::STILL }
}
