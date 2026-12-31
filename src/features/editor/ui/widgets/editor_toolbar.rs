use egui::{Align, Layout, Response, Ui};

use super::super::state::{DocumentAction, DocumentState, EditorState};
use super::EditorCommand;
use super::document_keys::toggle_full_screen;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiIcon, YuragiIcons, YuragiSpacing};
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
            for command in EditorCommand::EDIT {
                command_button(ui, texts, state, command);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let action = YuragiAction::Test;
                if with_keys(ui, texts, YuragiIcons::PLAY, texts.editor_test, action).clicked() {
                    state.start_test();
                }
                settings(ui);
                let action = YuragiAction::FullScreen;
                let label = texts.editor_full_screen;
                if with_keys(ui, texts, YuragiIcons::FULL_SCREEN, label, action).clicked() {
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
    let new = with_keys(ui, texts, YuragiIcons::NEW, texts.editor_new, YuragiAction::New);
    if new.clicked() {
        document.request(&ctx, state, DocumentAction::New);
    }
    let open = with_keys(ui, texts, YuragiIcons::OPEN, texts.editor_open, YuragiAction::Open);
    if open.clicked() {
        document.request(&ctx, state, DocumentAction::Open);
    }
    let save = with_keys(ui, texts, YuragiIcons::SAVE, texts.editor_save, YuragiAction::Save);
    if save.clicked() {
        document.save(&ctx, state);
    }
}

/// The button of a command, off while it has nothing to do.
pub fn command_button(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    command: EditorCommand,
) {
    let tip = tip(ui, texts, command.label(texts), command.action());
    let button = YuragiIconButton::new(command.icon(), command.label(texts)).tip(&tip);
    if button.enabled(command.is_enabled(state)).show(ui).clicked() {
        command.run(state);
    }
}

fn with_keys(
    ui: &mut Ui,
    texts: &YuragiTexts,
    icon: YuragiIcon,
    label: &str,
    action: YuragiAction,
) -> Response {
    let tip = tip(ui, texts, label, action);
    YuragiIconButton::new(icon, label).tip(&tip).show(ui)
}

/// The name of an action and its keys.
pub fn tip(ui: &Ui, texts: &YuragiTexts, label: &str, action: YuragiAction) -> String {
    texts.editor_tip(label, &ui.ctx().format_shortcut(&YuragiKeys::now(ui.ctx(), action)))
}
