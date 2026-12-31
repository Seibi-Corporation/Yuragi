use std::sync::Arc;

use egui::Rect;

use super::super::super::data::models::{Animation, OwnAnimation, Pose, Shape};
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiMotion;

/// A movement that goes on.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// With the steps when a person made it.
    Animate(Animation, Option<Arc<OwnAnimation>>),
    /// Back from the pose where an animation ended.
    Back,
    Morph {
        was: Box<Shape>,
        seconds: f32,
        curve: YuragiCurve,
    },
    /// It comes out of the frame of another one, like a drop.
    Split {
        from: Rect,
    },
}

impl Act {
    pub fn pose(&self, time: f32) -> Pose {
        match self {
            Self::Animate(animation, Some(own)) => own.pose(animation.curve.at(time)),
            Self::Animate(animation, None) => Pose::of(animation, time),
            _ => Pose::STILL,
        }
    }

    /// How long it waits, in its first pose.
    pub const fn delay(&self) -> f32 {
        if let Self::Animate(animation, _) = self { animation.delay } else { 0.0 }
    }

    pub const fn seconds(&self) -> f32 {
        match self {
            Self::Animate(animation, _) => animation.seconds,
            Self::Back => YuragiMotion::BACK,
            Self::Morph { seconds, .. } => *seconds,
            Self::Split { .. } => YuragiMotion::SPLIT,
        }
    }
}

/// The way of an object that a script moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Travel {
    pub from: Rect,
    pub seconds: f32,
    pub curve: YuragiCurve,
}

impl Travel {
    /// Where it is seen at a moment, from 0 to 1.
    #[must_use]
    pub fn frame(&self, to: Rect, time: f32) -> Rect {
        self.from.lerp_towards(&to, self.curve.at(time))
    }
}
