//! The background of a diagram.

use egui::{Color32, Context, Id};
use serde::{Deserialize, Serialize};

use super::{YuragiColors, YuragiPalette as P, YuragiTheme};

/// The color behind a diagram. Each one brings the theme whose lines and texts
/// read well on it, so a dark background turns the connectors light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YuragiBackdrop {
    /// The one of the theme of the app.
    #[default]
    Automatic,
    White,
    Vermilion,
    Amber,
    Green,
    Blue,
    Crimson,
    Ink,
}

impl YuragiBackdrop {
    pub const ALL: [Self; 8] = [
        Self::Automatic,
        Self::White,
        Self::Vermilion,
        Self::Amber,
        Self::Green,
        Self::Blue,
        Self::Crimson,
        Self::Ink,
    ];

    /// The theme of what is drawn on it, when the app shows `app`.
    #[must_use]
    pub const fn theme(self, app: YuragiTheme) -> YuragiTheme {
        match (self, app) {
            (Self::Automatic, _) => app,
            (Self::Ink, _) => YuragiTheme::Dark,
            (_, YuragiTheme::HighContrast) => YuragiTheme::HighContrast,
            _ => YuragiTheme::Light,
        }
    }

    #[must_use]
    pub const fn color(self, app: YuragiTheme) -> Color32 {
        match self {
            Self::Automatic => YuragiColors::for_theme(app).background,
            Self::White => P::WHITE,
            Self::Vermilion => P::VERMILION_100,
            Self::Amber => P::AMBER_100,
            Self::Green => P::GREEN_100,
            Self::Blue => P::BLUE_100,
            Self::Crimson => P::CRIMSON_100,
            Self::Ink => P::INK_900,
        }
    }

    /// Draws with the colors that go on this background.
    pub fn scope<R>(self, ctx: &Context, draw: impl FnOnce() -> R) -> R {
        let app = YuragiTheme::current(ctx);
        Self::draw_on(ctx, self.theme(app), self.color(app), draw)
    }

    pub(super) fn draw_on<R>(
        ctx: &Context,
        theme: YuragiTheme,
        color: Color32,
        draw: impl FnOnce() -> R,
    ) -> R {
        let app = YuragiTheme::current(ctx);
        theme.set_current(ctx);
        ctx.data_mut(|data| data.insert_temp(id(), Some(color)));
        let result = draw();
        ctx.data_mut(|data| data.insert_temp(id(), None::<Color32>));
        app.set_current(ctx);
        result
    }

    /// The background that is being drawn on, inside `scope`.
    pub(super) fn current(ctx: &Context) -> Option<Color32> {
        ctx.data(|data| data.get_temp::<Option<Color32>>(id())).flatten()
    }
}

fn id() -> Id {
    Id::unique("yuragi_backdrop")
}
