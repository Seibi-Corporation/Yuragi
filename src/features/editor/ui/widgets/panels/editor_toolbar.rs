use egui::{Align, Layout, Ui};

use super::super::super::state::{DocumentAction, DocumentState, EditorState};
use super::super::drawing::document_keys::toggle_full_screen;
use super::super::names::help::ToolButton;
use super::editor_command::EditorCommand;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::{YuragiIcons, YuragiSpacing};
use crate::core::widgets::YuragiIconButton;

/// The actions that are always at hand.
pub struct EditorToolbar;

impl EditorToolbar {
    /// Says if the person wants to go back to the start.
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        document: &mut DocumentState,
        shows_background: &mut bool,
        settings: impl FnOnce(&mut Ui),
    ) -> bool {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_4;
            let home = YuragiIconButton::new(YuragiIcons::BACK, texts.editor_home).show(ui);
            ui.add_space(YuragiSpacing::GAP_4);
            file(ui, texts, state, document);
            ui.add_space(YuragiSpacing::GAP_4);
            // What goes over or under is in the panel of the selection.
            let is_order = |one: &EditorCommand| EditorCommand::ORDER.contains(one);
            for command in EditorCommand::EDIT.into_iter().filter(|one| !is_order(one)) {
                command_button(ui, texts, state, command);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let action = YuragiAction::Test;
                if ToolButton::new(YuragiIcons::PLAY, texts.editor_test, action)
                    .show(ui, texts)
                    .clicked()
                {
                    state.start_test();
                }
                let record = YuragiAction::Record;
                if ToolButton::new(YuragiIcons::RECORD, texts.record_title, record)
                    .show(ui, texts)
                    .clicked()
                {
                    state.asks_to_record = true;
                }
                settings(ui);
                let action = YuragiAction::FullScreen;
                let label = texts.editor_full_screen;
                if ToolButton::new(YuragiIcons::FULL_SCREEN, label, action)
                    .show(ui, texts)
                    .clicked()
                {
                    toggle_full_screen(ui);
                }
                // Apart, or the ring of one would touch the other when it is on.
                ui.add_space(YuragiSpacing::GAP_4);
                let label = texts.editor_background;
                let background = YuragiIconButton::new(YuragiIcons::BACKGROUND, label);
                if background.selected(*shows_background).show(ui).clicked() {
                    *shows_background = !*shows_background;
                    // The panel is the one of the selection when there is one.
                    if *shows_background {
                        state.select([]);
                    }
                }
            });
            home.clicked()
        })
        .inner
    }
}

fn file(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, document: &mut DocumentState) {
    let ctx = ui.ctx().clone();
    let new =
        ToolButton::new(YuragiIcons::NEW, texts.editor_new, YuragiAction::New).show(ui, texts);
    if new.clicked() {
        document.request(&ctx, state, DocumentAction::New);
    }
    let open =
        ToolButton::new(YuragiIcons::OPEN, texts.editor_open, YuragiAction::Open).show(ui, texts);
    if open.clicked() {
        document.request(&ctx, state, DocumentAction::Open);
    }
    let save =
        ToolButton::new(YuragiIcons::SAVE, texts.editor_save, YuragiAction::Save).show(ui, texts);
    if save.clicked() {
        document.save(&ctx, state);
    }
    let export = ToolButton::new(YuragiIcons::EXPORT, texts.export_title, YuragiAction::Export);
    if export.show(ui, texts).clicked() {
        state.open_export();
    }
}

/// The button of a command, off while it has nothing to do.
pub fn command_button(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    command: EditorCommand,
) {
    let button = ToolButton::new(command.icon(), command.label(texts), command.action());
    if button.enabled(command.is_enabled(state)).show(ui, texts).clicked() {
        command.run(state);
    }
}
