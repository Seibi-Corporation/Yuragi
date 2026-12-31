use egui::Vec2;

use super::super::super::models::Pose;

const LONG: f32 = 0.28;
const STRONG: f32 = 0.24;
const SOFT: f32 = 0.12;

/// Two beats, one strong and one soft.
pub fn pose(done: f32) -> Pose {
    let beat = |at: f32, strong: f32| {
        let along = ((done - at) / LONG).clamp(0.0, 1.0);
        (along * std::f32::consts::PI).sin().powi(2) * strong
    };
    let size = 1.0 + beat(0.0, STRONG) + beat(0.22, SOFT) + beat(0.5, STRONG) + beat(0.72, SOFT);
    Pose { scale: Vec2::splat(size), ..Pose::STILL }
}
