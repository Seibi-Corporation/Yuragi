use egui::{Align, Layout, Ui};

use super::super::state::EditorState;
use super::EditorCommand;
use crate::core::constants::YuragiShortcuts;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiIcons, YuragiSpacing};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiIconButton};

/// The actions that are always at hand.
pub struct EditorToolbar;

impl EditorToolbar {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) -> bool {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_4;
            let home = YuragiIconButton::new(YuragiIcons::BACK, texts.editor_home).show(ui);
            ui.add_space(YuragiSpacing::GAP_4);
            for command in EditorCommand::EDIT {
                button(ui, texts, state, command);
            }
            // From right to left, so the zoom stays in the corner. The keyboard
            // goes in the same order as the eyes: plus, percent, minus.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                button(ui, texts, state, EditorCommand::Fit);
                button(ui, texts, state, EditorCommand::ZoomIn);
                zoom(ui, texts, state);
                button(ui, texts, state, EditorCommand::ZoomOut);
            });
            home.clicked()
        })
        .inner
    }
}

fn button(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, command: EditorCommand) {
    let label = command.label(texts);
    let tip = texts.editor_tip(label, &ui.ctx().format_shortcut(&command.keys()));
    let button = YuragiIconButton::new(command.icon(), label).tip(&tip);
    if button.enabled(command.is_enabled(state)).show(ui).clicked() {
        command.run(state);
    }
}

fn zoom(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let percent = (state.camera.zoom() * f32::from(PERCENT)).round().to_string();
    let label = texts.editor_percent(&percent);
    let keys = ui.ctx().format_shortcut(&YuragiShortcuts::ZOOM_RESET);
    let button = YuragiButton::new(&label, YuragiButtonVariant::Text).compact();
    let tip = texts.editor_tip(texts.editor_zoom_reset, &keys);
    if button.show(ui).on_hover_text(tip).clicked() {
        state.camera.reset_zoom();
    }
}

const PERCENT: u8 = 100;
