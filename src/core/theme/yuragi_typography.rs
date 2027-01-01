//! The text styles, all in Outfit.

use std::sync::Arc;

use egui::{Context, FontData, FontDefinitions, FontFamily, FontId};

/// A size, a line height and a weight that always go together.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YuragiTextStyle {
    pub size: f32,
    pub line: f32,
    pub weight: YuragiWeight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YuragiWeight {
    Light,
    Regular,
    Medium,
}

/// The type scale. Nothing in the interface is under 12 px.
pub struct YuragiTypography;

impl YuragiTypography {
    pub const DISPLAY: YuragiTextStyle = style(40.0, 48.0, YuragiWeight::Light);
    pub const TITLE_1: YuragiTextStyle = style(28.0, 36.0, YuragiWeight::Regular);
    pub const TITLE_2: YuragiTextStyle = style(20.0, 28.0, YuragiWeight::Medium);
    pub const TITLE_3: YuragiTextStyle = style(16.0, 24.0, YuragiWeight::Medium);
    pub const BODY: YuragiTextStyle = style(14.0, 20.0, YuragiWeight::Regular);
    pub const LABEL: YuragiTextStyle = style(13.0, 16.0, YuragiWeight::Medium);
    pub const CAPTION: YuragiTextStyle = style(12.0, 16.0, YuragiWeight::Regular);

    /// The name that its files have.
    pub const FAMILY: &'static str = "Outfit";
    /// One for each weight.
    pub const FILES: [&'static [u8]; 3] = [
        include_bytes!("../../../assets/fonts/outfit/Outfit-Light.ttf"),
        include_bytes!("../../../assets/fonts/outfit/Outfit-Regular.ttf"),
        include_bytes!("../../../assets/fonts/outfit/Outfit-Medium.ttf"),
    ];

    /// Loads Outfit. Called once, when the window is made.
    pub fn install(ctx: &Context) {
        let mut fonts = FontDefinitions::default();
        for (weight, bytes) in YuragiWeight::ALL.into_iter().zip(Self::FILES) {
            let name = weight.name().to_owned();
            fonts.font_data.insert(name.clone(), Arc::new(FontData::from_static(bytes)));
            let fallback =
                fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
            let family: Vec<_> = std::iter::once(name).chain(fallback).collect();
            fonts.families.insert(weight.family(), family);
        }
        ctx.set_fonts(fonts);
    }
}

impl YuragiTextStyle {
    #[must_use]
    pub fn font(self) -> FontId {
        FontId::new(self.size, self.weight.family())
    }
}

impl YuragiWeight {
    const ALL: [Self; 3] = [Self::Light, Self::Regular, Self::Medium];

    const fn name(self) -> &'static str {
        match self {
            Self::Light => "outfit_light",
            Self::Regular => "outfit_regular",
            Self::Medium => "outfit_medium",
        }
    }

    fn family(self) -> FontFamily {
        FontFamily::Name(self.name().into())
    }
}

const fn style(size: f32, line: f32, weight: YuragiWeight) -> YuragiTextStyle {
    YuragiTextStyle { size, line, weight }
}
