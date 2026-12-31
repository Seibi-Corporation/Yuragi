use egui::Vec2;

use super::super::super::models::Pose;

/// Comes from very near to its place.
pub fn pose(done: f32) -> Pose {
    let left = (1.0 - done).powi(3);
    Pose { scale: Vec2::splat(1.0 + left * 2.0), opacity: (done * 1.6).min(1.0), ..Pose::STILL }
}
