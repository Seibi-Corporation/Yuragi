use egui::vec2;

use super::super::super::models::Pose;

const JUMPS: f32 = 3.0;
const HEIGHT: f32 = 0.7;
const LOWER: f32 = 0.45;
const SQUASH: f32 = 0.22;

/// Jumps three times, each one lower, and squashes when it lands.
pub fn pose(done: f32) -> Pose {
    let jump = (done * JUMPS).min(JUMPS - f32::EPSILON);
    let (index, along) = (jump.floor(), jump.fract());
    let height = HEIGHT * LOWER.powf(index);
    let up = 4.0 * along * (1.0 - along);
    let floor = (1.0 - up).powi(4) * SQUASH * LOWER.powf(index) * (1.0 - done).sqrt();
    let floor = if done <= 0.0 { 0.0 } else { floor };
    Pose {
        offset: vec2(0.0, -height * up + floor / 2.0),
        scale: vec2(1.0 + floor, 1.0 - floor),
        ..Pose::STILL
    }
}
