use std::f32::consts::TAU;

use super::Pose;

/// One whole turn.
pub fn pose(done: f32) -> Pose {
    Pose { turn: done * TAU, ..Pose::STILL }
}
