use egui::{Ui, ViewportCommand};

use super::super::super::state::{DocumentAction, DocumentState, EditorState};
use crate::core::shortcuts::{YuragiAction, YuragiKeys};

/// The keys of the file and of the window. They answer even while writing.
pub struct DocumentKeys;

impl DocumentKeys {
    pub fn answer(ui: &Ui, state: &mut EditorState, document: &mut DocumentState) {
        let ctx = ui.ctx();
        let pressed = |action| YuragiKeys::pressed(ui, action);
        if pressed(YuragiAction::SaveAs) {
            document.save_as(ctx);
        }
        if pressed(YuragiAction::Save) {
            document.save(ctx, state);
        }
        if pressed(YuragiAction::Versions) {
            document.open_versions();
        }
        if pressed(YuragiAction::Open) {
            document.request(ctx, state, DocumentAction::Open);
        }
        if pressed(YuragiAction::New) {
            document.request(ctx, state, DocumentAction::New);
        }
        if pressed(YuragiAction::Present) {
            present(ui, state);
        }
        if pressed(YuragiAction::Test) {
            state.start_test();
        }
        if pressed(YuragiAction::FullScreen) {
            toggle_full_screen(ui);
        }
    }
}

/// Uses the whole screen, or goes back to the window.
pub fn toggle_full_screen(ui: &Ui) {
    let is_full = ui.input(|input| input.viewport().fullscreen.unwrap_or_default());
    ui.ctx().send_viewport_cmd(ViewportCommand::Fullscreen(!is_full));
}

/// The canvas alone, in the whole screen.
pub fn present(ui: &Ui, state: &mut EditorState) {
    let is_full = ui.input(|input| input.viewport().fullscreen.unwrap_or_default());
    state.start_show(!is_full);
    if !is_full {
        ui.ctx().send_viewport_cmd(ViewportCommand::Fullscreen(true));
    }
}
