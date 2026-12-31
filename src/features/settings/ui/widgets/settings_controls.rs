use egui::Ui;

use super::super::state::SettingsState;
use super::settings_choices::{languages, motions, themes};
use crate::core::theme::YuragiSpacing;
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoiceGroup, YuragiNotice, YuragiTone,
};

/// Theme, language and motion together, all in view.
pub struct SettingsControls;

impl SettingsControls {
    pub fn show(ui: &mut Ui, state: &mut SettingsState) {
        let texts = state.language().texts();
        let themes = themes(texts);
        let theme = YuragiChoiceGroup::new(texts.settings_theme, &themes);
        if let Some(chosen) = theme.show(ui, state.appearance()) {
            state.set_appearance(chosen);
        }
        ui.add_space(YuragiSpacing::GAP_12);
        let languages = languages(texts);
        let language = YuragiChoiceGroup::new(texts.settings_language, &languages);
        if let Some(chosen) = language.show(ui, state.language()) {
            state.set_language(chosen);
        }
        ui.add_space(YuragiSpacing::GAP_12);
        let motions = motions(texts);
        let motion = YuragiChoiceGroup::new(texts.settings_motion, &motions);
        if let Some(chosen) = motion.show(ui, state.motion()) {
            state.set_motion(chosen);
        }
        ui.add_space(YuragiSpacing::GAP_12);
        let label = texts.settings_shortcuts;
        if YuragiButton::new(label, YuragiButtonVariant::Secondary).show(ui).clicked() {
            state.open_shortcuts();
        }
        if let Some(failure) = state.failure() {
            ui.add_space(YuragiSpacing::GAP_12);
            YuragiNotice::new(failure.message(texts), YuragiTone::Error).show(ui);
        }
    }
}
