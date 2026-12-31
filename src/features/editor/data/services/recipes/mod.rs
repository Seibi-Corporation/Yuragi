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

use egui::Vec2;

use super::super::models::{Animation, Recipe};

/// How a shape is at one moment, compared with how it is when it rests.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// How far from its place, in its own widths and heights.
    pub offset: Vec2,
    pub scale: Vec2,
    /// In radians, to the right.
    pub turn: f32,
    /// From 0, not seen, to 1.
    pub opacity: f32,
}

impl Pose {
    pub const STILL: Self =
        Self { offset: Vec2::ZERO, scale: Vec2::splat(1.0), turn: 0.0, opacity: 1.0 };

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
        };
        // A curve that goes past its end must not ask for more than all.
        Self { opacity: pose.opacity.clamp(0.0, 1.0), scale: pose.scale.max(Vec2::ZERO), ..pose }
    }

    /// The numbers of the pose, to go from one to another.
    #[must_use]
    pub const fn numbers(self) -> [f32; 6] {
        let Self { offset, scale, turn, opacity } = self;
        [offset.x, offset.y, scale.x, scale.y, turn, opacity]
    }

    /// The same pose, this far away from it.
    #[must_use]
    pub fn away(self, by: [f32; 6]) -> Self {
        let [x, y, wide, tall, turn, opacity] = by;
        Self {
            offset: self.offset + Vec2::new(x, y),
            scale: (self.scale + Vec2::new(wide, tall)).max(Vec2::ZERO),
            turn: self.turn + turn,
            opacity: (self.opacity + opacity).clamp(0.0, 1.0),
        }
    }
}
