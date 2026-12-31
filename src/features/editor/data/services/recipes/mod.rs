//! How each animation goes, one in each file. To add one: write its file with a
//! `pose`, and name it in `Recipe` and in the match below.

mod blink;
mod drop;
mod fade;
mod flip;
mod jelly;
mod pop;
mod pulse;
mod shake;
mod slide;
mod spin;
mod steps;

pub use steps::steps_of;

use egui::Vec2;

use super::super::models::{Animation, Pose, Recipe};

impl Pose {
    /// The pose of an animation at a moment, from 0 to 1.
    #[must_use]
    pub fn of(animation: &Animation, time: f32) -> Self {
        if time >= 1.0 {
            return Self::STILL;
        }
        let done = animation.curve.at(time);
        let pose = match animation.recipe {
            Recipe::Fade => fade::pose(done),
            Recipe::Pop => pop::pose(done),
            Recipe::Slide => slide::pose(done),
            Recipe::Drop => drop::pose(done),
            Recipe::Jelly => jelly::pose(done),
            Recipe::Pulse => pulse::pose(done),
            Recipe::Shake => shake::pose(done),
            Recipe::Spin => spin::pose(done),
            Recipe::Flip => flip::pose(done),
            Recipe::Blink => blink::pose(done),
            // The steps of that one are in the diagram.
            Recipe::Own(_) => Self::STILL,
        };
        // A curve that goes past its end must not ask for more than all.
        Self { opacity: pose.opacity.clamp(0.0, 1.0), scale: pose.scale.max(Vec2::ZERO), ..pose }
    }
}
