//! The colors a person gives to what they draw.

use crate::core::l10n::YuragiTexts;
use egui::Color32;
use serde::{Deserialize, Serialize};

use super::{YuragiPalette as P, YuragiTheme};

/// A color by its name, so a diagram also reads well in another theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YuragiSwatch {
    #[default]
    Paper,
    Vermilion,
    Amber,
    Green,
    Blue,
    Crimson,
    Ink,
}

/// The fill, outline and text of a shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YuragiSwatchColors {
    pub fill: Color32,
    pub outline: Color32,
    pub text: Color32,
    /// The light of a lamp that is on, and what stands out over `outline`.
    pub glow: Color32,
}

impl YuragiSwatch {
    #[must_use]
    pub const fn name(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Paper => texts.editor_paper,
            Self::Vermilion => texts.editor_vermilion,
            Self::Amber => texts.editor_amber,
            Self::Green => texts.editor_green,
            Self::Blue => texts.editor_blue,
            Self::Crimson => texts.editor_crimson,
            Self::Ink => texts.editor_ink,
        }
    }

    pub const ALL: [Self; 7] = [
        Self::Paper,
        Self::Vermilion,
        Self::Amber,
        Self::Green,
        Self::Blue,
        Self::Crimson,
        Self::Ink,
    ];

    #[must_use]
    pub const fn colors(self, theme: YuragiTheme) -> YuragiSwatchColors {
        let glow = match self {
            Self::Paper | Self::Amber => P::AMBER_400,
            Self::Vermilion => P::VERMILION_400,
            Self::Green => P::GREEN_300,
            Self::Blue => P::BLUE_300,
            Self::Crimson => P::CRIMSON_300,
            Self::Ink => match theme {
                YuragiTheme::Light
                | YuragiTheme::HighContrast
                | YuragiTheme::Vivid
                | YuragiTheme::Pastel => P::WHITE,
                _ => P::INK_800,
            },
        };
        let base = self.base(theme);
        YuragiSwatchColors { glow, ..base }
    }

    const fn base(self, theme: YuragiTheme) -> YuragiSwatchColors {
        match theme {
            YuragiTheme::Light => match self {
                Self::Paper => colors(P::WHITE, P::INK_800, P::INK_800),
                Self::Vermilion => colors(P::VERMILION_100, P::VERMILION_700, P::INK_800),
                Self::Amber => colors(P::AMBER_100, P::AMBER_800, P::INK_800),
                Self::Green => colors(P::GREEN_100, P::GREEN_700, P::INK_800),
                Self::Blue => colors(P::BLUE_100, P::BLUE_600, P::INK_800),
                Self::Crimson => colors(P::CRIMSON_100, P::CRIMSON_600, P::INK_800),
                Self::Ink => colors(P::INK_800, P::INK_800, P::WHITE),
            },
            YuragiTheme::Dark => match self {
                Self::Paper => colors(P::INK_800, P::INK_200, P::WHITE),
                Self::Vermilion => colors(P::VERMILION_900, P::VERMILION_300, P::WHITE),
                Self::Amber => colors(P::AMBER_900, P::AMBER_400, P::WHITE),
                Self::Green => colors(P::GREEN_900, P::GREEN_300, P::WHITE),
                Self::Blue => colors(P::BLUE_900, P::BLUE_300, P::WHITE),
                Self::Crimson => colors(P::CRIMSON_900, P::CRIMSON_300, P::WHITE),
                Self::Ink => colors(P::INK_100, P::INK_100, P::INK_800),
            },
            YuragiTheme::HighContrast => match self {
                Self::Paper => colors(P::WHITE, P::BLACK, P::BLACK),
                Self::Vermilion => colors(P::WHITE, P::VERMILION_800, P::BLACK),
                Self::Amber => colors(P::WHITE, P::AMBER_900, P::BLACK),
                Self::Green => colors(P::WHITE, P::GREEN_800, P::BLACK),
                Self::Blue => colors(P::WHITE, P::BLUE_700, P::BLACK),
                Self::Crimson => colors(P::WHITE, P::CRIMSON_700, P::BLACK),
                Self::Ink => colors(P::BLACK, P::BLACK, P::WHITE),
            },
            YuragiTheme::Vivid => match self {
                Self::Paper => colors(P::INK_50, P::INK_800, P::INK_800),
                Self::Vermilion => colors(P::VERMILION_600, P::VERMILION_600, P::WHITE),
                Self::Amber => colors(P::AMBER_400, P::AMBER_800, P::INK_800),
                Self::Green => colors(P::GREEN_700, P::GREEN_700, P::WHITE),
                Self::Blue => colors(P::BLUE_600, P::BLUE_600, P::WHITE),
                Self::Crimson => colors(P::CRIMSON_600, P::CRIMSON_600, P::WHITE),
                Self::Ink => colors(P::INK_800, P::INK_800, P::WHITE),
            },
            YuragiTheme::Pastel => match self {
                Self::Paper => colors(P::WHITE, P::INK_800, P::INK_800),
                Self::Vermilion => colors(P::VERMILION_300, P::VERMILION_800, P::INK_800),
                Self::Amber => colors(P::AMBER_400, P::AMBER_800, P::INK_800),
                Self::Green => colors(P::GREEN_300, P::GREEN_800, P::INK_800),
                Self::Blue => colors(P::BLUE_300, P::BLUE_700, P::INK_800),
                Self::Crimson => colors(P::CRIMSON_300, P::CRIMSON_700, P::INK_900),
                Self::Ink => colors(P::INK_800, P::INK_800, P::WHITE),
            },
            YuragiTheme::Blueprint => self.lines(P::BLUE_900, P::WHITE),
            YuragiTheme::Chalkboard => self.lines(P::GREEN_900, P::WHITE),
            YuragiTheme::Neon => {
                let YuragiSwatchColors { outline, .. } = self.lines(P::INK_900, P::WHITE);
                self.lines(P::INK_900, outline)
            }
        }
    }
}

impl YuragiSwatch {
    /// Only its outline, over the background.
    const fn lines(self, back: Color32, text: Color32) -> YuragiSwatchColors {
        let outline = match self {
            Self::Paper => P::WHITE,
            Self::Vermilion => P::VERMILION_400,
            Self::Amber => P::AMBER_400,
            Self::Green => P::GREEN_300,
            Self::Blue => P::BLUE_300,
            Self::Crimson => P::CRIMSON_300,
            Self::Ink => return colors(P::INK_100, P::INK_100, P::INK_800),
        };
        colors(back, outline, text)
    }
}

const fn colors(fill: Color32, outline: Color32, text: Color32) -> YuragiSwatchColors {
    YuragiSwatchColors { fill, outline, text, glow: fill }
}
