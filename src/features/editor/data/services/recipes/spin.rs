use std::f32::consts::TAU;

use super::super::super::models::Pose;

/// One whole turn.
pub fn pose(done: f32) -> Pose {
    Pose { turn: done * TAU, ..Pose::STILL }
}
