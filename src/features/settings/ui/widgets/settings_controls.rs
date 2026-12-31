use egui::Ui;

use super::super::super::data::models::{Appearance, Motion};
use super::super::state::SettingsState;
use crate::core::l10n::AppLanguage;
use crate::core::theme::YuragiSpacing;
use crate::core::widgets::{YuragiChoice, YuragiChoiceGroup, YuragiNotice, YuragiTone};

/// Theme and language, for any screen that shows them.
pub struct SettingsControls;

impl SettingsControls {
    pub fn show(ui: &mut Ui, state: &mut SettingsState) {
        let texts = state.language().texts();
        let themes = [
            YuragiChoice { value: Appearance::System, label: texts.settings_theme_system },
            YuragiChoice { value: Appearance::Light, label: texts.settings_theme_light },
            YuragiChoice { value: Appearance::Dark, label: texts.settings_theme_dark },
            YuragiChoice {
                value: Appearance::HighContrast,
                label: texts.settings_theme_high_contrast,
            },
        ];
        let languages = AppLanguage::ALL.map(|value| YuragiChoice {
            value,
            label: match value {
                AppLanguage::English => texts.settings_language_english,
                AppLanguage::Spanish => texts.settings_language_spanish,
            },
        });
        let theme = YuragiChoiceGroup::new(texts.settings_theme, &themes);
        if let Some(appearance) = theme.show(ui, state.appearance()) {
            state.set_appearance(appearance);
        }
        ui.add_space(YuragiSpacing::GAP_12);
        let language = YuragiChoiceGroup::new(texts.settings_language, &languages);
        if let Some(chosen) = language.show(ui, state.language()) {
            state.set_language(chosen);
        }
        ui.add_space(YuragiSpacing::GAP_12);
        let motions = [
            YuragiChoice { value: Motion::Full, label: texts.settings_motion_full },
            YuragiChoice { value: Motion::Reduced, label: texts.settings_motion_reduced },
        ];
        let motion = YuragiChoiceGroup::new(texts.settings_motion, &motions);
        if let Some(chosen) = motion.show(ui, state.motion()) {
            state.set_motion(chosen);
        }
        if let Some(failure) = state.failure() {
            ui.add_space(YuragiSpacing::GAP_12);
            YuragiNotice::new(failure.message(texts), YuragiTone::Error).show(ui);
        }
    }
}
