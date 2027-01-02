use egui::{Context, OpenUrl};

use super::YuragiApp;
use crate::core::constants::WebPlaces;
use crate::features::editor::DocumentAction;
use crate::features::updates::{UpdateAction, UpdateStage, UpdateWindow};

impl YuragiApp {
    /// What is left to do when the window is gone.
    pub fn finish(&mut self) {
        self.editor.finish_recording();
        self.updates.finish();
    }

    /// The new version, over anything but another question.
    pub(super) fn update_app(&mut self, ctx: &Context) {
        self.updates.go_on(ctx);
        let document = self.editor.document();
        let (is_asking, is_closing) = (document.question().is_some(), document.is_closing());
        if !is_asking && !is_closing {
            // They were asked to save, and went on with their work.
            self.updates.stay();
        }
        let is_covered = ctx.memory(|memory| memory.top_modal_layer().is_some());
        let waits = is_asking || is_closing || (is_covered && !self.tells_update);
        self.tells_update = self.updates.stage() != UpdateStage::Quiet && !waits;
        if !self.tells_update {
            return;
        }
        let texts = self.settings.language().texts();
        match UpdateWindow::show(ctx, texts, &self.updates) {
            Some(UpdateAction::Bring) => self.updates.bring(ctx),
            Some(UpdateAction::OpenPage) => {
                ctx.open_url(OpenUrl::new_tab(WebPlaces::LAST));
                self.updates.later();
            }
            Some(UpdateAction::Later) => self.updates.later(),
            Some(UpdateAction::Restart) => {
                self.updates.restart();
                self.editor.request(ctx, DocumentAction::Close);
            }
            Some(UpdateAction::Leave) => self.editor.request(ctx, DocumentAction::Close),
            None => {}
        }
    }
}
