use egui::Context;
use serde::{Deserialize, Serialize};

use crate::core::theme::{YuragiBackdrop, YuragiDress, YuragiHand, YuragiTheme};

/// What repeats on the background, to draw in line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pattern {
    #[default]
    Dots,
    Lines,
    Plain,
}

/// What is behind a diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Background {
    pub color: YuragiBackdrop,
    pub pattern: Pattern,
    #[serde(skip_serializing_if = "YuragiDress::is_usual")]
    pub dress: YuragiDress,
    /// Its lines are as the ones of a hand.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub is_hand: bool,
}

impl Background {
    /// The theme of what is drawn on it, when the app shows `app`.
    #[must_use]
    pub const fn theme(self, app: YuragiTheme) -> YuragiTheme {
        self.dress.theme(self.color, app)
    }

    /// Draws with the colors that go on it.
    pub fn scope<R>(self, ctx: &Context, draw: impl FnOnce() -> R) -> R {
        YuragiHand::scope(self.is_hand, ctx, || self.dress.scope(self.color, ctx, draw))
    }
}
