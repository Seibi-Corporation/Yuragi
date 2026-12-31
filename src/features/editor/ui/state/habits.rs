use std::sync::Arc;

use super::super::super::data::models::{Animation, GestureMove, Gestures, OwnAnimation, Pose};
use super::act::Act;
use crate::core::theme::YuragiMotion;

/// What answers to each gesture, ready to play.
#[derive(Debug, Clone)]
pub struct Habits {
    pub gestures: Gestures,
    kept: Vec<OwnAnimation>,
}

impl Default for Habits {
    fn default() -> Self {
        Self::of(&Gestures::default(), &[])
    }
}

impl Habits {
    #[must_use]
    pub fn of(gestures: &Gestures, kept: &[OwnAnimation]) -> Self {
        Self { gestures: gestures.clone(), kept: kept.to_vec() }
    }

    #[must_use]
    pub fn is_of(&self, gestures: &Gestures, kept: &[OwnAnimation]) -> bool {
        self.gestures == *gestures && self.kept == kept
    }

    /// At the speed that the person wants.
    fn found(&self, gesture: &GestureMove) -> Option<(Animation, Option<&OwnAnimation>)> {
        let (animation, own) = gesture.found(&self.kept)?;
        let seconds = animation.seconds / self.gestures.pace.max(f32::EPSILON);
        Some((Animation { seconds, ..animation }, own))
    }

    #[must_use]
    pub fn appear(&self) -> Option<(Animation, Option<&OwnAnimation>)> {
        self.found(&self.gestures.appear)
    }

    #[must_use]
    pub fn carry(&self) -> Option<(Animation, Option<&OwnAnimation>)> {
        self.found(&self.gestures.carry)
    }

    #[must_use]
    pub fn land(&self) -> Option<(Animation, Option<&OwnAnimation>)> {
        self.found(&self.gestures.land)
    }

    #[must_use]
    pub fn leave(&self) -> Option<Leave> {
        let (animation, own) = self.found(&self.gestures.leave)?;
        Some(Leave(Act::Animate(animation, own.cloned().map(Arc::new))))
    }

    /// How long a new connector takes to be drawn.
    #[must_use]
    pub fn line(&self) -> Option<f32> {
        self.gestures.draws_lines.then_some(YuragiMotion::LINE_DRAWN / self.gestures.pace)
    }
}

/// The way out of a shape: an animation that goes backwards.
#[derive(Debug, Clone)]
pub struct Leave(Act);

impl Leave {
    #[must_use]
    pub const fn of(animation: Animation) -> Self {
        Self(Act::Animate(animation, None))
    }

    #[must_use]
    pub const fn seconds(&self) -> f32 {
        self.0.seconds()
    }

    #[must_use]
    pub fn pose(&self, done: f32) -> Pose {
        if let Act::Animate(animation, None) = &self.0 {
            return Pose::leaving(animation, done);
        }
        self.0.pose(1.0 - done)
    }
}
