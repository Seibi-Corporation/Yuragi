use egui::{Align, Layout, Ui};

use super::super::super::state::EditorState;
use super::super::drawing::document_keys::toggle_full_screen;
use super::super::names::help::tip;
use super::super::panels::editor_command::EditorCommand;
use super::super::panels::editor_toolbar::command_button;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiIcons, YuragiSpacing};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiIconButton};

/// The bar over the table where a widget is drawn.
pub struct WorkshopBar;

/// What the person wants to do with the widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkshopAnswer {
    Save,
    Leave,
}

impl WorkshopBar {
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
    ) -> Option<WorkshopAnswer> {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_4;
            let leave = YuragiIconButton::new(YuragiIcons::BACK, texts.common_back).show(ui);
            ui.add_space(YuragiSpacing::GAP_4);
            for command in EditorCommand::EDIT {
                command_button(ui, texts, state, command);
            }
            let save = ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let save = YuragiButton::new(texts.library_save, YuragiButtonVariant::Primary);
                let save = save.icon(YuragiIcons::CHECK).compact().show(ui);
                ui.add_space(YuragiSpacing::GAP_8);
                let label = texts.editor_test;
                let words = tip(ui, texts, label, YuragiAction::Test);
                let test = YuragiIconButton::new(YuragiIcons::PLAY, label).tip(&words);
                if test.show(ui).clicked() {
                    state.start_test();
                }
                save
            });
            let is_saved = save.inner.clicked() || YuragiKeys::pressed(ui, YuragiAction::Save);
            let leaves = leave.clicked().then_some(WorkshopAnswer::Leave);
            is_saved.then_some(WorkshopAnswer::Save).or(leaves)
        })
        .inner
    }

    /// The keys that the table shares with the canvas.
    pub fn keys(ui: &Ui, state: &mut EditorState) {
        if YuragiKeys::pressed(ui, YuragiAction::Test) {
            state.start_test();
        }
        if YuragiKeys::pressed(ui, YuragiAction::FullScreen) {
            toggle_full_screen(ui);
        }
    }
}
