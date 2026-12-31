use std::f32::consts::TAU;

use egui::vec2;

use super::super::super::models::Pose;

const LEANS: f32 = 2.5;

/// Leans to one side and to the other while it moves, as if it was going to fall.
pub fn pose(done: f32) -> Pose {
    let lean = (done * LEANS * TAU).sin() * (1.0 - done).powf(1.2);
    Pose { offset: vec2(lean * 0.22, 0.0), turn: lean * 0.14, ..Pose::STILL }
}
