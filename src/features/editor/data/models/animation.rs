use serde::{Deserialize, Serialize};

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
}

impl Recipe {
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
}

impl Animation {
    pub const SHORTEST: f32 = YuragiMotion::SHORTEST;
    pub const LONGEST: f32 = YuragiMotion::LONGEST;

    #[must_use]
    pub const fn new(recipe: Recipe, seconds: f32) -> Self {
        Self { recipe, seconds, curve: YuragiCurve::EASE_IN_OUT }
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        (Self::SHORTEST..=Self::LONGEST).contains(&self.seconds)
            && self.curve.is_finite()
            && self.curve == self.curve.within_limits()
    }
}
