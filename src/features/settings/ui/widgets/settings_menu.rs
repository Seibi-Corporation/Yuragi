use egui::Ui;

use super::super::state::SettingsState;
use super::SettingsControls;
use crate::core::theme::YuragiIcons;
use crate::core::widgets::{YuragiIconButton, YuragiMenu};

/// A button that opens the theme, the language and the motion.
pub struct SettingsMenu;

impl SettingsMenu {
    /// `over_drawing` gives the button a fill, to read over anything.
    pub fn show(ui: &mut Ui, state: &mut SettingsState, over_drawing: bool) {
        let label = state.language().texts().settings_open;
        let button = YuragiIconButton::new(YuragiIcons::SETTINGS, label);
        let button = if over_drawing { button.outlined() } else { button }.show(ui);
        YuragiMenu::show(&button, |ui| SettingsControls::show(ui, state));
    }
}
