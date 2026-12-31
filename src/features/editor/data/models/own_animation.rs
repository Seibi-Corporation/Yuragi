use serde::{Deserialize, Serialize};

use super::Pose;
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiMotion;

/// The number of an animation of a person inside a diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct OwnId(pub u32);

/// How the shape is at one moment, and the curve that brings it there.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Step {
    /// From 0, the start, to 1.
    pub at: f32,
    pub pose: Pose,
    #[serde(default = "Step::curve")]
    pub curve: YuragiCurve,
}

impl Step {
    /// The curve when nobody says another.
    pub const CURVE: YuragiCurve = YuragiCurve::EASE_IN_OUT;

    const fn curve() -> YuragiCurve {
        Self::CURVE
    }
}

/// An animation that a person made, step by step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnAnimation {
    pub name: String,
    pub steps: Vec<Step>,
}

impl OwnAnimation {
    pub const MOST_STEPS: usize = 64;

    /// The pose at a moment, from 0 to 1. Without a step at the start or at the
    /// end, there it is at rest.
    #[must_use]
    pub fn pose(&self, time: f32) -> Pose {
        pose_of(&self.steps, time)
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        let in_order = self.steps.windows(2).all(|pair| pair[0].at < pair[1].at);
        let are_right = self.steps.iter().all(|step| {
            (0.0..=1.0).contains(&step.at)
                && step.pose.is_right()
                && step.curve.is_finite()
                && step.curve == step.curve.within_limits()
        });
        let count = self.steps.len();
        in_order && are_right && (1..=Self::MOST_STEPS).contains(&count)
    }

    /// It would go on and off too fast, which can hurt who looks at it.
    #[must_use]
    pub fn flashes(&self, seconds: f32) -> bool {
        let mut turns: u8 = 0;
        let mut was_up = None;
        let mut last = self.pose(0.0).opacity;
        for step in &self.steps {
            let now = step.pose.opacity;
            if (now - last).abs() < YuragiMotion::FLASH {
                continue;
            }
            let is_up = now > last;
            turns = turns.saturating_add(u8::from(was_up != Some(is_up)));
            was_up = Some(is_up);
            last = now;
        }
        // On and off is one flash.
        f32::from(turns) / 2.0 / seconds.max(f32::EPSILON) > YuragiMotion::FLASHES
    }
}

pub fn pose_of(steps: &[Step], time: f32) -> Pose {
    let rest = |at| Step { at, pose: Pose::STILL, curve: Step::CURVE };
    let after = steps.iter().position(|step| step.at >= time);
    let before = after.unwrap_or(steps.len()).checked_sub(1);
    let from = before.and_then(|index| steps.get(index)).copied().unwrap_or_else(|| rest(0.0));
    let to = after.and_then(|index| steps.get(index)).copied().unwrap_or_else(|| rest(1.0));
    let long = to.at - from.at;
    if long <= 0.0 {
        return to.pose;
    }
    from.pose.toward(to.pose, to.curve.at((time - from.at) / long))
}
