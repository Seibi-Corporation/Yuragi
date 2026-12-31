use std::f32::consts::{PI, TAU};

use egui::vec2;

use super::super::super::models::Pose;

const NODS: f32 = 2.0;

/// Goes down and up two times, as who says yes.
pub fn pose(done: f32) -> Pose {
    let down = (done * NODS * TAU).sin() * (done * PI).sin();
    Pose {
        offset: vec2(0.0, down * 0.16),
        scale: vec2(1.0, 1.0 - down.abs() * 0.06),
        ..Pose::STILL
    }
}
