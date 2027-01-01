use egui::Context;

use super::super::state::{RecordDesk, RecordStage, Wanted};
use super::super::widgets::{RecordStrip, RecordWindow};
use super::EditorScreen;
use crate::core::l10n::YuragiTexts;

/// The video of the window, whatever screen is open.
impl EditorScreen {
    #[must_use]
    pub const fn recording(&self) -> &RecordDesk {
        &self.recording
    }

    pub const fn recording_mut(&mut self) -> &mut RecordDesk {
        &mut self.recording
    }

    /// The app closes, and what was recorded has to be whole.
    pub fn finish_recording(&mut self) {
        let Self { state, workshop, recording, .. } = self;
        let state = workshop.as_mut().map_or(state, |workshop| &mut workshop.state);
        recording.finish(&mut state.room);
    }

    pub(super) fn record(&mut self, ctx: &Context, texts: &YuragiTexts) {
        let Self { state, workshop, recording, document, .. } = self;
        let state = workshop.as_mut().map_or(state, |workshop| &mut workshop.state);
        if std::mem::take(&mut state.asks_to_record) {
            recording.open_or_stop(&mut state.room);
        }
        let canvas = state.camera.view();
        if let Some(done) = recording.go_on(ctx, &mut state.room, canvas) {
            state.video.tell(done);
        }
        RecordWindow::show(ctx, texts, recording);
        if recording.take_wish() {
            document.ask(ctx, Wanted::Recording, texts.record_name);
        }
        let now = ctx.input(|input| input.time);
        let is_shown = std::mem::take(&mut recording.is_shown);
        // While it is presented nothing covers it: the keys end it too.
        if !is_shown && recording.stage(now) != RecordStage::Nothing && state.show().is_none() {
            RecordStrip::float(ctx, texts, recording, &mut state.room);
            recording.is_shown = false;
        }
    }
}
