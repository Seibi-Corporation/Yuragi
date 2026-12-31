use egui::vec2;

use super::super::super::models::Pose;

/// Comes up from below while it is seen.
pub fn pose(done: f32) -> Pose {
    let left = (1.0 - done).powi(3);
    Pose { offset: vec2(0.0, left * 0.8), opacity: (done * 2.0).min(1.0), ..Pose::STILL }
}
