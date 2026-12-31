use egui::{Ui, ViewportCommand};

use super::super::state::{DocumentAction, DocumentState, EditorState};
use crate::core::constants::YuragiShortcuts;

/// The keys of the file and of the window. They answer even while writing.
pub struct DocumentKeys;

impl DocumentKeys {
    pub fn answer(ui: &Ui, state: &mut EditorState, document: &mut DocumentState) {
        let ctx = ui.ctx();
        let pressed = |keys| ui.input_mut(|input| input.consume_shortcut(&keys));
        // The one with Shift first: the other would also take it.
        if pressed(YuragiShortcuts::SAVE_AS) {
            document.save_as(ctx);
        }
        if pressed(YuragiShortcuts::SAVE) {
            document.save(ctx, state);
        }
        if pressed(YuragiShortcuts::OPEN) {
            document.request(ctx, state, DocumentAction::Open);
        }
        if pressed(YuragiShortcuts::NEW) {
            document.request(ctx, state, DocumentAction::New);
        }
        if pressed(YuragiShortcuts::TEST) {
            state.start_test();
        }
        if pressed(YuragiShortcuts::FULL_SCREEN) {
            toggle_full_screen(ui);
        }
    }
}

/// Uses the whole screen, or goes back to the window.
pub fn toggle_full_screen(ui: &Ui) {
    let is_full = ui.input(|input| input.viewport().fullscreen.unwrap_or_default());
    ui.ctx().send_viewport_cmd(ViewportCommand::Fullscreen(!is_full));
}
