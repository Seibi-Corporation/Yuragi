use egui::Ui;

use super::super::state::SettingsState;
use super::SettingsControls;
use super::settings_choices::{languages, motions, themes};
use crate::core::theme::{YuragiIcons, YuragiSpacing};
use crate::core::widgets::{
    YuragiIconButton, YuragiIconSelect, YuragiMenu, YuragiNotice, YuragiTone,
};

/// The buttons that change the settings, for any screen.
pub struct SettingsMenu;

impl SettingsMenu {
    /// One button for each: theme, language and motion. From right to left.
    pub fn show_apart(ui: &mut Ui, state: &mut SettingsState) {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        let texts = state.language().texts();
        let label = texts.settings_shortcuts;
        let shortcuts = YuragiIconButton::new(YuragiIcons::KEYBOARD, label).outlined();
        if shortcuts.show(ui).clicked() {
            state.open_shortcuts();
        }
        let motions = motions(texts);
        let motion = YuragiIconSelect::new(YuragiIcons::MOTION, texts.settings_motion, &motions);
        if let Some(chosen) = motion.show(ui, state.motion()) {
            state.set_motion(chosen);
        }
        let languages = languages(texts);
        let label = texts.settings_language;
        let language = YuragiIconSelect::new(YuragiIcons::LANGUAGE, label, &languages);
        if let Some(chosen) = language.show(ui, state.language()) {
            state.set_language(chosen);
        }
        let themes = themes(texts);
        let theme = YuragiIconSelect::new(YuragiIcons::THEME, texts.settings_theme, &themes);
        if let Some(chosen) = theme.show(ui, state.appearance()) {
            state.set_appearance(chosen);
        }
        if let Some(failure) = state.failure() {
            YuragiNotice::new(failure.message(texts), YuragiTone::Error).show(ui);
        }
    }

    /// One button with everything, for a bar with little room.
    pub fn show(ui: &mut Ui, state: &mut SettingsState) {
        let label = state.language().texts().settings_open;
        let button = YuragiIconButton::new(YuragiIcons::SETTINGS, label).show(ui);
        YuragiMenu::show(&button, |ui| SettingsControls::show(ui, state));
    }
}
