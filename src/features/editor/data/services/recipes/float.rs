use std::f32::consts::{PI, TAU};

use egui::vec2;

use super::super::super::models::Pose;

/// Goes up slowly, stays in the air and comes back.
pub fn pose(done: f32) -> Pose {
    let up = (done * PI).sin();
    let sway = (done * TAU * 2.0).sin() * up;
    Pose { offset: vec2(sway * 0.05, -up * 0.3), turn: sway * 0.04, ..Pose::STILL }
}
