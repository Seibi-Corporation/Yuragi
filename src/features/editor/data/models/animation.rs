use serde::{Deserialize, Serialize};

use super::OwnId;
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiMotion;

/// A way to move that is asked by its name. How each one goes is in
/// `services/recipes`, one in each file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Recipe {
    Fade,
    Pop,
    Slide,
    Drop,
    Jelly,
    Pulse,
    Shake,
    Spin,
    Flip,
    Blink,
    /// One that a person made. The diagram has its steps.
    Own(OwnId),
}

impl Recipe {
    /// The ones that come with the app.
    pub const ALL: [Self; 10] = [
        Self::Fade,
        Self::Pop,
        Self::Slide,
        Self::Drop,
        Self::Jelly,
        Self::Pulse,
        Self::Shake,
        Self::Spin,
        Self::Flip,
        Self::Blink,
    ];
}

/// A recipe, how long it takes and how it speeds up.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    pub recipe: Recipe,
    pub seconds: f32,
    #[serde(default)]
    pub curve: YuragiCurve,
    /// How long it waits before it begins.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub delay: f32,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde")]
fn is_zero(delay: &f32) -> bool {
    *delay <= 0.0
}

impl Animation {
    pub const SHORTEST: f32 = YuragiMotion::SHORTEST;
    pub const LONGEST: f32 = YuragiMotion::LONGEST;

    #[must_use]
    pub const fn new(recipe: Recipe, seconds: f32) -> Self {
        Self { recipe, seconds, curve: YuragiCurve::EASE_IN_OUT, delay: 0.0 }
    }

    /// With no curve over the ones of its steps.
    #[must_use]
    pub const fn even(recipe: Recipe, seconds: f32) -> Self {
        Self { recipe, seconds, curve: YuragiCurve::LINEAR, delay: 0.0 }
    }

    /// The same, when the animations of a person have other numbers.
    #[must_use]
    pub fn renumbered(self, find: impl Fn(OwnId) -> OwnId) -> Self {
        let recipe = match self.recipe {
            Recipe::Own(id) => Recipe::Own(find(id)),
            recipe => recipe,
        };
        Self { recipe, ..self }
    }

    #[must_use]
    pub const fn own(&self) -> Option<OwnId> {
        if let Recipe::Own(id) = self.recipe { Some(id) } else { None }
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        (Self::SHORTEST..=Self::LONGEST).contains(&self.seconds)
            && (0.0..=Self::LONGEST).contains(&self.delay)
            && self.curve.is_finite()
            && self.curve == self.curve.within_limits()
    }
}
