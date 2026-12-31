//! How each animation goes, one in each file. To add one: write its file with a
//! `pose`, and name it in `Recipe` and in the match below.

mod blink;
mod bounce;
mod drop;
mod fade;
mod flip;
mod float;
mod heartbeat;
mod jelly;
mod nod;
mod pop;
mod pulse;
mod rise;
mod shake;
mod slide;
mod spin;
mod steps;
mod stretch;
mod swing;
mod tada;
mod tumble;
mod whirl;
mod wobble;
mod zoom;

pub use steps::copy_of;

use egui::Vec2;

use super::super::models::{Animation, Pose, Recipe, Trick};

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
            Recipe::Bounce => bounce::pose(done),
            Recipe::Swing => swing::pose(done),
            Recipe::Heartbeat => heartbeat::pose(done),
            Recipe::Tada => tada::pose(done),
            Recipe::Rise => rise::pose(done),
            Recipe::Zoom => zoom::pose(done),
            Recipe::Whirl => whirl::pose(done),
            Recipe::Tumble => tumble::pose(done),
            Recipe::Nod => nod::pose(done),
            Recipe::Wobble => wobble::pose(done),
            Recipe::Float => float::pose(done),
            Recipe::Stretch => stretch::pose(done),
            Recipe::Trick(kind) => {
                let trick = Trick { kind, done: done.clamp(0.0, 1.0), whole: None };
                Self { trick: Some(trick), ..Self::STILL }
            }
            // The steps of that one are in the diagram.
            Recipe::Own(_) | Recipe::Use => Self::STILL,
        };
        // A curve that goes past its end must not ask for more than all.
        Self { opacity: pose.opacity.clamp(0.0, 1.0), scale: pose.scale.max(Vec2::ZERO), ..pose }
    }
    /// The way out: the same backwards. What comes out of a figure does not go
    /// back into it, so then it is the figure that goes away.
    #[must_use]
    pub fn leaving(animation: &Animation, time: f32) -> Self {
        let Recipe::Trick(kind) = animation.recipe else { return Self::of(animation, 1.0 - time) };
        if !kind.is_over() {
            return Self::of(animation, 1.0 - time);
        }
        let done = time.clamp(0.0, 1.0);
        let opacity = 1.0 - done * done;
        Self { trick: Some(Trick { kind, done, whole: None }), opacity, ..Self::STILL }
    }
}
