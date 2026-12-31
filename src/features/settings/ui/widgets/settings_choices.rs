use super::super::super::data::models::{Appearance, Motion};
use crate::core::l10n::{AppLanguage, YuragiTexts};
use crate::core::widgets::YuragiChoice;

pub const fn themes(texts: &YuragiTexts) -> [YuragiChoice<'static, Appearance>; 4] {
    [
        YuragiChoice { value: Appearance::System, label: texts.settings_theme_system },
        YuragiChoice { value: Appearance::Light, label: texts.settings_theme_light },
        YuragiChoice { value: Appearance::Dark, label: texts.settings_theme_dark },
        YuragiChoice { value: Appearance::HighContrast, label: texts.settings_theme_high_contrast },
    ]
}

pub const fn languages(texts: &YuragiTexts) -> [YuragiChoice<'static, AppLanguage>; 2] {
    [
        YuragiChoice { value: AppLanguage::Spanish, label: texts.settings_language_spanish },
        YuragiChoice { value: AppLanguage::English, label: texts.settings_language_english },
    ]
}

pub const fn motions(texts: &YuragiTexts) -> [YuragiChoice<'static, Motion>; 2] {
    [
        YuragiChoice { value: Motion::Full, label: texts.settings_motion_full },
        YuragiChoice { value: Motion::Reduced, label: texts.settings_motion_reduced },
    ]
}
