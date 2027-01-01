//! The whole look of a diagram, in one choice.

use egui::{Color32, Context};
use serde::{Deserialize, Serialize};

use super::{YuragiBackdrop, YuragiColors, YuragiTheme};

/// How a diagram is dressed: its background, and what each color of the palette
/// is on it. The colors keep their names, so it can change at any time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YuragiDress {
    /// The one of the app, over the background that the person wants.
    #[default]
    Yuragi,
    /// Solid colors with white words.
    Vivid,
    /// Soft colors with a dark outline.
    Pastel,
    /// White lines on blue, as the plan of a house.
    Blueprint,
    Chalkboard,
    /// Lines of light at night.
    Neon,
}

impl YuragiDress {
    pub const ALL: [Self; 6] =
        [Self::Yuragi, Self::Vivid, Self::Pastel, Self::Blueprint, Self::Chalkboard, Self::Neon];

    #[must_use]
    pub fn is_usual(&self) -> bool {
        *self == Self::default()
    }

    /// Who needs more contrast has it in every diagram.
    const fn own(self, app: YuragiTheme) -> Option<YuragiTheme> {
        match (self, app) {
            (Self::Yuragi, _) | (_, YuragiTheme::HighContrast) => None,
            (Self::Vivid, _) => Some(YuragiTheme::Vivid),
            (Self::Pastel, _) => Some(YuragiTheme::Pastel),
            (Self::Blueprint, _) => Some(YuragiTheme::Blueprint),
            (Self::Chalkboard, _) => Some(YuragiTheme::Chalkboard),
            (Self::Neon, _) => Some(YuragiTheme::Neon),
        }
    }

    /// The theme of what is drawn, when the app shows `app`.
    #[must_use]
    pub const fn theme(self, backdrop: YuragiBackdrop, app: YuragiTheme) -> YuragiTheme {
        match self.own(app) {
            Some(theme) => theme,
            None => backdrop.theme(app),
        }
    }

    #[must_use]
    pub const fn color(self, backdrop: YuragiBackdrop, app: YuragiTheme) -> Color32 {
        match self.own(app) {
            Some(theme) => YuragiColors::for_theme(theme).background,
            None => backdrop.color(app),
        }
    }

    /// Draws with the colors that go on this background.
    pub fn scope<R>(self, backdrop: YuragiBackdrop, ctx: &Context, draw: impl FnOnce() -> R) -> R {
        let app = YuragiTheme::current(ctx);
        YuragiBackdrop::draw_on(ctx, self.theme(backdrop, app), self.color(backdrop, app), draw)
    }
}
