use std::f32::consts::{PI, TAU};

use egui::Vec2;

use super::super::super::models::Pose;

const SHAKES: f32 = 4.0;
const REACH: f32 = 0.12;

/// Takes a breath, grows and shakes with joy.
pub fn pose(done: f32) -> Pose {
    let grown = (done * PI).sin();
    let breath = -(done * PI * 2.0).sin().max(0.0) * (1.0 - done).powi(4) * 0.5;
    let turn = (done * SHAKES * TAU).sin() * grown * REACH;
    Pose { scale: Vec2::splat(1.0 + grown * 0.22 + breath), turn, ..Pose::STILL }
}
