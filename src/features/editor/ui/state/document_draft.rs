//! The work that is not in a file yet.

use std::time::Duration;

use egui::Context;

use super::super::super::data::models::WorkDraft;
use super::{DocumentState, EditorState, Notice};

/// How often unsaved work goes to the draft.
const DRAFT_EVERY: Duration = Duration::from_secs(2);

impl DocumentState {
    /// Brings back the work that was not saved. Says if there was some.
    pub fn recover(&mut self, state: &mut EditorState) -> bool {
        let Some(draft) = self.repository.draft() else { return false };
        self.saved = draft
            .path
            .as_deref()
            .and_then(|path| self.repository.open(path).ok())
            .unwrap_or_default();
        self.path = draft.path;
        state.replace(draft.diagram);
        self.notice = Some(Notice::Recovered);
        true
    }

    /// The name that a new file gets, if the person does not say another one.
    pub(super) fn proposed(&self) -> String {
        let known = self.name().or_else(|| self.born.clone());
        known.unwrap_or_else(|| self.untitled.clone())
    }

    pub(super) fn keep_draft(&mut self, ctx: &Context, state: &EditorState) {
        if self.is_saved(state) && self.drafted.take().is_some() {
            // Undone back to what the file has: the draft would bring old work.
            self.repository.forget_draft();
        }
        let is_drafted =
            self.drafted.as_ref().unwrap_or(&self.saved).is_same_document(state.diagram());
        if is_drafted || state.gesture().is_some() || self.is_closing {
            return;
        }
        let now = ctx.input(|input| input.time);
        let left = DRAFT_EVERY.as_secs_f64() - (now - self.drafted_at);
        if left > 0.0 {
            ctx.request_repaint_after(Duration::from_secs_f64(left));
            return;
        }
        let draft = WorkDraft { diagram: state.diagram().clone(), path: self.path.clone() };
        // A draft that fails is not worth a message: the work is still here.
        let _ = self.repository.keep_draft(&draft);
        self.drafted = Some(draft.diagram);
        self.drafted_at = now;
    }
}
