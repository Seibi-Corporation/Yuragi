use egui::{Context, Rect};

use super::super::super::state::{DocumentState, LibraryNotice, LibraryState, Notice};
use crate::core::l10n::YuragiTexts;
use crate::core::widgets::{YuragiToast, YuragiToastEnd, YuragiTone};

/// What happened with the file or the widgets, floating over the canvas.
pub struct DocumentToast;

impl DocumentToast {
    pub fn show(
        ctx: &Context,
        texts: &YuragiTexts,
        document: &mut DocumentState,
        library: &mut LibraryState,
        place: Rect,
    ) {
        // One at a time: the file is more urgent.
        let Some(notice) = document.notice() else {
            widgets(ctx, texts, library, place);
            return;
        };
        let (message, tone) = match notice {
            Notice::Failed(failure) => (failure.message(texts), YuragiTone::Error),
            Notice::Recovered => (texts.editor_recovered, YuragiTone::Info),
        };
        if YuragiToast::new(message, tone, texts.common_close).show(ctx, place).is_some() {
            document.close_notice();
        }
    }
}

fn widgets(ctx: &Context, texts: &YuragiTexts, library: &mut LibraryState, place: Rect) {
    let Some(notice) = library.notice() else { return };
    let (message, tone) = match notice {
        LibraryNotice::Saved(name) => (texts.editor_widget_saved(name), YuragiTone::Success),
        LibraryNotice::Removed(_, widget) => {
            (texts.editor_widget_removed(&widget.name), YuragiTone::Info)
        }
        LibraryNotice::Brought(0) => (texts.library_brought_nothing.to_owned(), YuragiTone::Info),
        LibraryNotice::Brought(count) => {
            (texts.library_brought(&count.to_string()), YuragiTone::Success)
        }
        LibraryNotice::Shared(count) => {
            (texts.library_shared(&count.to_string()), YuragiTone::Success)
        }
        LibraryNotice::Textures(count) => {
            (texts.cubes_textures_ready(&count.to_string()), YuragiTone::Success)
        }
        LibraryNotice::Logo(name) => (texts.techs_logo_ready(name), YuragiTone::Success),
        LibraryNotice::Logos(count) => {
            (texts.techs_logos_ready(&count.to_string()), YuragiTone::Success)
        }
        LibraryNotice::CopiedText(true) => (texts.reading_copied.to_owned(), YuragiTone::Success),
        LibraryNotice::CopiedText(false) => (texts.reading_nothing.to_owned(), YuragiTone::Info),
        LibraryNotice::Failed(failure) => (failure.message(texts).to_owned(), YuragiTone::Error),
    };
    let mut toast = YuragiToast::new(&message, tone, texts.common_close);
    if matches!(notice, LibraryNotice::Removed(..)) {
        toast = toast.action(texts.editor_undo);
    }
    match toast.show(ctx, place) {
        Some(YuragiToastEnd::Acted) => library.bring_back(),
        Some(YuragiToastEnd::Closed) => library.close_notice(),
        None => {}
    }
}
