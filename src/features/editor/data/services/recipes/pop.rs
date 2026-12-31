use egui::Vec2;

use super::super::super::models::Pose;

/// How small it starts.
const FROM: f32 = 0.4;

/// Grows a little too much and settles.
pub fn pose(done: f32) -> Pose {
    Pose {
        scale: Vec2::splat(egui::lerp(FROM..=1.0, done)),
        opacity: (done * 2.0).clamp(0.0, 1.0),
        ..Pose::STILL
    }
}
