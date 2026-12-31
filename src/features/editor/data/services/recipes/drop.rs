use egui::vec2;

use super::super::super::models::Pose;

/// From how high it falls, in its own heights.
const HEIGHT: f32 = 1.5;
/// Each bounce: when it ends, and how high it goes as a part of the fall.
const BOUNCES: [(f32, f32); 3] = [(0.5, 1.0), (0.8, 0.25), (1.0, 0.06)];

/// Falls from above and bounces twice.
pub fn pose(done: f32) -> Pose {
    let mut start = -BOUNCES[0].0;
    let mut above = 0.0;
    for (end, high) in BOUNCES {
        if done < end {
            // A parabola that touches the floor at both ends of the bounce.
            let along = (done - start) / (end - start);
            above = 4.0 * along * (1.0 - along) * high;
            break;
        }
        start = end;
    }
    Pose { offset: vec2(0.0, -HEIGHT * above), ..Pose::STILL }
}
