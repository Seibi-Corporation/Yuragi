//! The raw colors of the brand. Screens never use them: they ask `YuragiColors`.

use egui::Color32;

/// Tonal ranges measured for WCAG 2.2. 500 is the base, except the ink: 800.
pub struct YuragiPalette;

impl YuragiPalette {
    /// How much of the light of a color each of its parts gives, and the light
    /// that there always is, as WCAG 2.2 says.
    pub const LUMINANCE: [f32; 3] = [0.2126, 0.7152, 0.0722];
    pub const LUMINANCE_LEAST: f32 = 0.05;
    pub const WHITE: Color32 = Color32::WHITE;
    pub const BLACK: Color32 = Color32::BLACK;
    pub const SHADE: Color32 = Color32::from_black_alpha(52);
    pub const SHADE_DARK: Color32 = Color32::from_rgba_premultiplied(64, 64, 64, 64);
    pub const SHADE_STRONG: Color32 = Color32::from_black_alpha(96);

    pub const INK_50: Color32 = Color32::from_rgb(0xF2, 0xF1, 0xF3);
    pub const INK_100: Color32 = Color32::from_rgb(0xE3, 0xE1, 0xE4);
    pub const INK_200: Color32 = Color32::from_rgb(0xC6, 0xC4, 0xC9);
    pub const INK_300: Color32 = Color32::from_rgb(0xA7, 0xA4, 0xAC);
    pub const INK_400: Color32 = Color32::from_rgb(0x87, 0x82, 0x8D);
    pub const INK_500: Color32 = Color32::from_rgb(0x6E, 0x69, 0x76);
    pub const INK_600: Color32 = Color32::from_rgb(0x54, 0x4D, 0x5D);
    pub const INK_700: Color32 = Color32::from_rgb(0x3A, 0x32, 0x44);
    pub const INK_800: Color32 = Color32::from_rgb(0x24, 0x1B, 0x2F);
    pub const INK_900: Color32 = Color32::from_rgb(0x17, 0x11, 0x1F);

    pub const VERMILION_100: Color32 = Color32::from_rgb(0xFD, 0xE4, 0xDF);
    pub const VERMILION_300: Color32 = Color32::from_rgb(0xF7, 0xA3, 0x92);
    pub const VERMILION_400: Color32 = Color32::from_rgb(0xF4, 0x78, 0x60);
    pub const VERMILION_500: Color32 = Color32::from_rgb(0xF0, 0x4E, 0x2E);
    pub const VERMILION_600: Color32 = Color32::from_rgb(0xCC, 0x43, 0x2B);
    pub const VERMILION_700: Color32 = Color32::from_rgb(0xA9, 0x39, 0x28);
    pub const VERMILION_800: Color32 = Color32::from_rgb(0x81, 0x2C, 0x24);
    pub const VERMILION_900: Color32 = Color32::from_rgb(0x55, 0x1F, 0x20);

    pub const GREEN_100: Color32 = Color32::from_rgb(0xDD, 0xF0, 0xE7);
    pub const GREEN_300: Color32 = Color32::from_rgb(0x8B, 0xCC, 0xAD);
    pub const GREEN_500: Color32 = Color32::from_rgb(0x1F, 0x9D, 0x61);
    pub const GREEN_700: Color32 = Color32::from_rgb(0x1B, 0x6E, 0x4A);
    pub const GREEN_800: Color32 = Color32::from_rgb(0x18, 0x54, 0x3E);
    pub const GREEN_900: Color32 = Color32::from_rgb(0x16, 0x3A, 0x31);

    pub const AMBER_100: Color32 = Color32::from_rgb(0xFD, 0xF3, 0xE1);
    pub const AMBER_400: Color32 = Color32::from_rgb(0xF5, 0xC4, 0x65);
    pub const AMBER_800: Color32 = Color32::from_rgb(0x82, 0x5E, 0x27);
    pub const AMBER_900: Color32 = Color32::from_rgb(0x5A, 0x40, 0x22);

    pub const CRIMSON_100: Color32 = Color32::from_rgb(0xF6, 0xDC, 0xE6);
    pub const CRIMSON_300: Color32 = Color32::from_rgb(0xDF, 0x87, 0xAA);
    pub const CRIMSON_500: Color32 = Color32::from_rgb(0xC2, 0x18, 0x5B);
    pub const CRIMSON_600: Color32 = Color32::from_rgb(0xA6, 0x16, 0x51);
    pub const CRIMSON_700: Color32 = Color32::from_rgb(0x8A, 0x14, 0x46);
    pub const CRIMSON_900: Color32 = Color32::from_rgb(0x4A, 0x0F, 0x2F);

    pub const BLUE_100: Color32 = Color32::from_rgb(0xE0, 0xE9, 0xF8);
    pub const BLUE_300: Color32 = Color32::from_rgb(0x93, 0xB4, 0xE7);
    pub const BLUE_500: Color32 = Color32::from_rgb(0x2F, 0x6F, 0xD0);
    pub const BLUE_600: Color32 = Color32::from_rgb(0x2A, 0x5F, 0xB3);
    pub const BLUE_700: Color32 = Color32::from_rgb(0x26, 0x4F, 0x96);
    pub const BLUE_900: Color32 = Color32::from_rgb(0x1B, 0x2B, 0x54);
}
