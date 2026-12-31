use std::f32::consts::PI;

use super::super::super::models::Pose;

const BLINKS: f32 = 2.0;
const DIMS: f32 = 0.85;

/// Goes out and comes back, twice. Slow enough to be safe to look at.
pub fn pose(done: f32) -> Pose {
    Pose { opacity: 1.0 - DIMS * (done * PI * BLINKS).sin().abs(), ..Pose::STILL }
}
