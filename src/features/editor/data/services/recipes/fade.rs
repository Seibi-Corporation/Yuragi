use super::super::super::models::Pose;

/// Comes out of nothing.
pub fn pose(done: f32) -> Pose {
    Pose { opacity: done, ..Pose::STILL }
}
