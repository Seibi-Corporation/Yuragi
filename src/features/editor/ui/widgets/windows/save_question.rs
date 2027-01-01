use egui::Context;

use super::super::super::state::DocumentState;
use crate::core::l10n::YuragiTexts;
use crate::core::widgets::{YuragiDialog, YuragiDialogAnswer};

/// Asks what to do with the changes that are not saved.
pub struct SaveQuestion;

impl SaveQuestion {
    pub fn show(
        ctx: &Context,
        texts: &YuragiTexts,
        document: &DocumentState,
    ) -> Option<YuragiDialogAnswer> {
        let name = document.name().unwrap_or_else(|| texts.editor_untitled.to_owned());
        YuragiDialog {
            title: texts.editor_question_title,
            message: &texts.editor_question_message(&name),
            accept: texts.editor_save,
            decline: texts.editor_discard,
            cancel: texts.common_cancel,
        }
        .show(ctx)
    }
}
