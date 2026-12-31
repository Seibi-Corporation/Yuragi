use egui::Vec2;
use serde::{Deserialize, Serialize};

use super::Trick;
use crate::core::theme::YuragiMotion;

/// How a shape is at one moment, compared with how it is when it rests.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "[f32; 6]", into = "[f32; 6]")]
pub struct Pose {
    /// How far from its place, in its own widths and heights.
    pub offset: Vec2,
    pub scale: Vec2,
    /// In radians, to the right.
    pub turn: f32,
    /// From 0, not seen, to 1.
    pub opacity: f32,
    /// What it does besides. It is not kept in a file: a recipe gives it.
    pub trick: Option<Trick>,
}

impl From<[f32; 6]> for Pose {
    fn from([x, y, wide, tall, turn, opacity]: [f32; 6]) -> Self {
        Self { offset: Vec2::new(x, y), scale: Vec2::new(wide, tall), turn, opacity, trick: None }
    }
}

impl From<Pose> for [f32; 6] {
    fn from(pose: Pose) -> Self {
        pose.numbers()
    }
}

impl Pose {
    pub const STILL: Self =
        Self { offset: Vec2::ZERO, scale: Vec2::splat(1.0), turn: 0.0, opacity: 1.0, trick: None };
    /// How far it can go: sizes of itself, times its size, and radians.
    pub const FARTHEST: f32 = YuragiMotion::FARTHEST;
    pub const LARGEST: f32 = YuragiMotion::FARTHEST;
    pub const MOST_TURN: f32 = Self::FARTHEST * std::f32::consts::TAU;

    /// The numbers of the pose, to go from one to another.
    #[must_use]
    pub const fn numbers(self) -> [f32; 6] {
        let Self { offset, scale, turn, opacity, .. } = self;
        [offset.x, offset.y, scale.x, scale.y, turn, opacity]
    }

    /// The same pose, this far away from it.
    #[must_use]
    pub fn away(self, by: [f32; 6]) -> Self {
        let own = self.numbers();
        let moved = Self::from(std::array::from_fn(|index| own[index] + by[index]));
        Self { trick: self.trick, ..moved }.seen()
    }

    /// Two movements at once.
    #[must_use]
    pub fn with(self, other: Self) -> Self {
        Self {
            offset: self.offset + other.offset,
            scale: self.scale * other.scale,
            turn: self.turn + other.turn,
            opacity: self.opacity * other.opacity,
            trick: self.trick.or(other.trick),
        }
    }

    /// Between this one and another. A curve can go past both.
    #[must_use]
    pub fn toward(self, other: Self, done: f32) -> Self {
        let (from, to) = (self.numbers(), other.numbers());
        Self::from(std::array::from_fn(|index| egui::lerp(from[index]..=to[index], done))).seen()
    }

    /// Nothing is less than nothing.
    fn seen(self) -> Self {
        Self { scale: self.scale.max(Vec2::ZERO), opacity: self.opacity.clamp(0.0, 1.0), ..self }
    }

    /// The nearest one that a shape can have.
    #[must_use]
    pub fn within_limits(self) -> Self {
        let far = Vec2::splat(Self::FARTHEST);
        Self {
            offset: self.offset.clamp(-far, far),
            scale: self.scale.clamp(Vec2::ZERO, Vec2::splat(Self::LARGEST)),
            turn: self.turn.clamp(-Self::MOST_TURN, Self::MOST_TURN),
            opacity: self.opacity.clamp(0.0, 1.0),
            trick: self.trick,
        }
    }

    #[must_use]
    pub fn is_right(self) -> bool {
        let far = [self.offset.x, self.offset.y].iter().all(|far| far.abs() <= Self::FARTHEST);
        let sizes = 0.0..=Self::LARGEST;
        far && sizes.contains(&self.scale.x)
            && sizes.contains(&self.scale.y)
            && self.turn.abs() <= Self::MOST_TURN
            && (0.0..=1.0).contains(&self.opacity)
    }
}
