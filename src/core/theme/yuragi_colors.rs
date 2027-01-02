//! What each color is for, in each theme.

use egui::{Color32, Rgba};

use super::{YuragiBackdrop, YuragiPalette as P, YuragiTheme};

/// The color of every role. Screens read it with `YuragiColors::of(ui.ctx())`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YuragiColors {
    pub background: Color32,
    pub surface: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub link: Color32,
    pub border: Color32,
    pub divider: Color32,
    /// The dots of the canvas: only decoration.
    pub grid: Color32,
    /// The shadow on the edge of a scroll with something behind it.
    pub shade: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub disabled_fill: Color32,
    pub disabled_text: Color32,
    pub focus_ring: Color32,
    /// Outline of what is selected on the canvas, and its guides.
    pub selection: Color32,
    pub primary: YuragiFill,
    pub accent: YuragiFill,
    pub danger: YuragiFill,
    pub info: YuragiTint,
    pub success: YuragiTint,
    pub warning: YuragiTint,
    pub error: YuragiTint,
}

/// A solid fill in its three states, and the text that goes on top.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YuragiFill {
    pub rest: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub text: Color32,
}

/// A soft fill and the color of its icon and words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YuragiTint {
    pub fill: Color32,
    pub text: Color32,
}

impl YuragiColors {
    /// The colors of the theme the app shows now.
    #[must_use]
    pub fn of(ctx: &egui::Context) -> Self {
        let colors = Self::for_theme(YuragiTheme::current(ctx));
        // On the canvas, the background is the one of the diagram.
        match YuragiBackdrop::current(ctx) {
            Some(background) => Self { background, ..colors },
            None => colors,
        }
    }

    /// How much two colors are told apart, from 1 to 21, as WCAG 2.2 says.
    #[must_use]
    pub fn contrast(one: Color32, other: Color32) -> f32 {
        let (one, other) = (light(one), light(other));
        one.max(other) / one.min(other)
    }

    /// The color for words over any fill: of the dark one and the light one,
    /// the one with more contrast.
    #[must_use]
    pub fn over(fill: Color32) -> Color32 {
        let (dark, white) = (Self::for_theme(YuragiTheme::Light).text, P::WHITE);
        let is_light = light(fill) / light(dark) > light(white) / light(fill);
        if is_light { dark } else { white }
    }

    #[must_use]
    pub const fn for_theme(theme: YuragiTheme) -> Self {
        match theme {
            YuragiTheme::Light => LIGHT,
            YuragiTheme::Dark => DARK,
            YuragiTheme::HighContrast => HIGH_CONTRAST,
            YuragiTheme::Vivid => on(LIGHT, P::WHITE, P::INK_100, P::VERMILION_500),
            YuragiTheme::Pastel => on(LIGHT, P::AMBER_100, P::AMBER_400, P::VERMILION_600),
            YuragiTheme::Blueprint => on(DARK, P::BLUE_900, P::BLUE_700, P::AMBER_400),
            YuragiTheme::Chalkboard => on(DARK, P::GREEN_900, P::GREEN_800, P::AMBER_400),
            YuragiTheme::Neon => on(DARK, P::INK_900, P::INK_800, P::VERMILION_500),
        }
    }
}

fn light(color: Color32) -> f32 {
    let [red, green, blue, _] = Rgba::from(color).to_array();
    let [r, g, b] = P::LUMINANCE;
    red * r + green * g + blue * b + P::LUMINANCE_LEAST
}

/// The colors of a theme over another background.
const fn on(
    theme: YuragiColors,
    background: Color32,
    grid: Color32,
    mark: Color32,
) -> YuragiColors {
    YuragiColors { background, grid, selection: mark, ..theme }
}

const fn fill(rest: Color32, hover: Color32, pressed: Color32, text: Color32) -> YuragiFill {
    YuragiFill { rest, hover, pressed, text }
}

const fn tint(fill: Color32, text: Color32) -> YuragiTint {
    YuragiTint { fill, text }
}

const LIGHT: YuragiColors = YuragiColors {
    background: P::INK_50,
    surface: P::WHITE,
    text: P::INK_800,
    muted: P::INK_600,
    link: P::VERMILION_700,
    border: P::INK_500,
    divider: P::INK_200,
    grid: P::INK_200,
    shade: P::SHADE,
    hover: P::INK_100,
    pressed: P::INK_200,
    disabled_fill: P::INK_100,
    disabled_text: P::INK_400,
    focus_ring: P::BLUE_500,
    selection: P::VERMILION_600,
    primary: fill(P::INK_800, P::INK_700, P::INK_900, P::WHITE),
    accent: fill(P::VERMILION_500, P::VERMILION_400, P::VERMILION_300, P::INK_800),
    danger: fill(P::CRIMSON_500, P::CRIMSON_600, P::CRIMSON_700, P::WHITE),
    info: tint(P::BLUE_100, P::BLUE_600),
    success: tint(P::GREEN_100, P::GREEN_700),
    warning: tint(P::AMBER_100, P::AMBER_800),
    error: tint(P::CRIMSON_100, P::CRIMSON_600),
};

const DARK: YuragiColors = YuragiColors {
    background: P::INK_900,
    surface: P::INK_800,
    text: P::WHITE,
    muted: P::INK_300,
    link: P::VERMILION_300,
    border: P::INK_400,
    divider: P::INK_700,
    grid: P::INK_700,
    shade: P::SHADE_DARK,
    hover: P::INK_700,
    pressed: P::INK_600,
    disabled_fill: P::INK_700,
    disabled_text: P::INK_400,
    focus_ring: P::BLUE_300,
    selection: P::VERMILION_500,
    primary: fill(P::WHITE, P::INK_100, P::INK_200, P::INK_800),
    accent: fill(P::VERMILION_500, P::VERMILION_400, P::VERMILION_300, P::INK_800),
    danger: fill(P::CRIMSON_300, P::CRIMSON_100, P::WHITE, P::INK_800),
    info: tint(P::BLUE_900, P::BLUE_300),
    success: tint(P::GREEN_900, P::GREEN_300),
    warning: tint(P::AMBER_900, P::AMBER_400),
    error: tint(P::CRIMSON_900, P::CRIMSON_300),
};

const HIGH_CONTRAST: YuragiColors = YuragiColors {
    background: P::WHITE,
    surface: P::WHITE,
    text: P::BLACK,
    muted: P::INK_700,
    link: P::VERMILION_800,
    border: P::BLACK,
    divider: P::BLACK,
    grid: P::INK_300,
    shade: P::SHADE_STRONG,
    hover: P::INK_100,
    pressed: P::INK_200,
    disabled_fill: P::WHITE,
    disabled_text: P::INK_500,
    focus_ring: P::BLUE_700,
    selection: P::VERMILION_700,
    primary: fill(P::BLACK, P::INK_700, P::INK_600, P::WHITE),
    accent: fill(P::VERMILION_500, P::VERMILION_400, P::VERMILION_300, P::BLACK),
    danger: fill(P::CRIMSON_700, P::CRIMSON_600, P::CRIMSON_500, P::WHITE),
    info: tint(P::WHITE, P::BLUE_700),
    success: tint(P::WHITE, P::GREEN_800),
    warning: tint(P::WHITE, P::AMBER_900),
    error: tint(P::WHITE, P::CRIMSON_700),
};
