use egui::{Context, Rect};

use super::super::state::{DocumentState, Notice};
use crate::core::l10n::YuragiTexts;
use crate::core::widgets::{YuragiToast, YuragiTone};

/// What happened with the file, floating over the canvas.
pub struct DocumentToast;

impl DocumentToast {
    pub fn show(ctx: &Context, texts: &YuragiTexts, document: &mut DocumentState, place: Rect) {
        let Some(notice) = document.notice() else { return };
        let (message, tone) = match notice {
            Notice::Failed(failure) => (failure.message(texts), YuragiTone::Error),
            Notice::Recovered => (texts.editor_recovered, YuragiTone::Info),
        };
        if YuragiToast::new(message, tone, texts.common_close).show(ctx, place) {
            document.close_notice();
        }
    }
}
