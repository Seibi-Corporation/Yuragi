use serde::{Deserialize, Serialize};

use super::{Animation, OwnAnimation, ReadyNoise, Recipe};
use crate::core::theme::YuragiMotion;

/// The animation that answers when a person does something while drawing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gestures {
    pub appear: GestureMove,
    /// It goes backwards.
    pub leave: GestureMove,
    /// What is carried with Ctrl and A gets out of shape.
    pub is_soft: bool,
    /// Again and again while something is dragged.
    pub carry: GestureMove,
    /// When it is let go.
    pub land: GestureMove,
    /// A new connector goes from one shape to the other.
    pub draws_lines: bool,
    /// How fast all of them go, where one is as they are.
    pub pace: f32,
}

impl Gestures {
    pub const PACES: [f32; 4] = YuragiMotion::GESTURE_PACES;

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        let all = [&self.appear, &self.leave, &self.carry, &self.land];
        all.into_iter().all(GestureMove::is_right) && Self::PACES.contains(&self.pace)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GestureMove {
    pub kind: GestureKind,
    pub seconds: f32,
    /// What is heard with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noise: Option<ReadyNoise>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GestureKind {
    Nothing,
    Recipe(Recipe),
    /// One of the person, by its name.
    Own(String),
}

impl Default for Gestures {
    fn default() -> Self {
        let pop =
            |seconds| GestureMove { kind: GestureKind::Recipe(Recipe::Pop), seconds, noise: None };
        let nothing = GestureMove {
            kind: GestureKind::Nothing,
            seconds: YuragiMotion::GESTURE_SECONDS,
            noise: None,
        };
        Self {
            appear: pop(YuragiMotion::MEDIUM),
            leave: pop(YuragiMotion::SHORT),
            is_soft: true,
            carry: nothing.clone(),
            land: nothing,
            draws_lines: true,
            pace: 1.0,
        }
    }
}

impl GestureMove {
    /// What moves, with its steps. `None` when it does not, or when that
    /// animation is not kept any more.
    #[must_use]
    pub fn found<'a>(
        &self,
        kept: &'a [OwnAnimation],
    ) -> Option<(Animation, Option<&'a OwnAnimation>)> {
        match &self.kind {
            GestureKind::Nothing | GestureKind::Recipe(Recipe::Own(_)) => None,
            GestureKind::Recipe(recipe) => Some((Animation::new(*recipe, self.seconds), None)),
            GestureKind::Own(name) => {
                let own = kept.iter().find(|own| own.name == *name)?;
                // The recipe does not matter: the steps are at its side.
                Some((Animation::even(Recipe::Fade, self.seconds), Some(own)))
            }
        }
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        (YuragiMotion::SHORTEST..=YuragiMotion::LONGEST).contains(&self.seconds)
    }
}
