use egui::vec2;

use super::super::super::models::Pose;

/// Comes from the left, as wide as itself.
pub fn pose(done: f32) -> Pose {
    Pose { offset: vec2(done - 1.0, 0.0), opacity: done.clamp(0.0, 1.0), ..Pose::STILL }
}
