use std::sync::Arc;

use super::super::super::data::models::{Animation, GestureMove, Gestures, OwnAnimation, Pose};
use super::act::Act;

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

    #[must_use]
    pub fn appear(&self) -> Option<(Animation, Option<&OwnAnimation>)> {
        self.gestures.appear.found(&self.kept)
    }

    #[must_use]
    pub fn leave(&self) -> Option<Leave> {
        Leave::of(&self.gestures.leave, &self.kept)
    }
}

/// The way out of a shape: an animation that goes backwards.
#[derive(Debug, Clone)]
pub struct Leave(Act);

impl Leave {
    fn of(gesture: &GestureMove, kept: &[OwnAnimation]) -> Option<Self> {
        let (animation, own) = gesture.found(kept)?;
        Some(Self(Act::Animate(animation, own.cloned().map(Arc::new))))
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
