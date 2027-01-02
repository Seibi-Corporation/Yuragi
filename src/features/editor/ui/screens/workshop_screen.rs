use egui::Ui;

use super::super::state::{DeskState, DocumentState, LibraryState, Workshop};
use super::super::widgets::{DocumentToast, StatusBar, WorkshopAnswer, WorkshopBar};
use super::editor_panels::{EditorPanels, Side};
use crate::core::l10n::YuragiTexts;
use crate::core::widgets::{YuragiDialog, YuragiDialogAnswer};

/// The table where a widget is drawn part by part.
pub struct WorkshopScreen;

impl WorkshopScreen {
    /// `Some` when the person is done, with the number of a new widget.
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        workshop: &mut Workshop,
        library: &mut LibraryState,
        desk: &mut DeskState,
        document: &mut DocumentState,
    ) -> Option<Option<usize>> {
        let state = &mut workshop.state;
        let panels = EditorPanels::new(ui.ctx(), state, library);
        if state.player().is_some() {
            panels.play(ui, texts, state);
            return None;
        }
        let answer = panels.top(ui, |ui| WorkshopBar::show(ui, texts, state));
        let title = texts.library_editing(&workshop.name);
        panels.bottom(ui, |ui| StatusBar::show_title(ui, texts, state, desk, &title));
        let wants_library = panels.show(ui, texts, state, library, desk, Side::Parts);
        DocumentToast::show(ui.ctx(), texts, document, library, state.camera.view());
        if ui.memory(egui::Memory::top_modal_layer).is_none() {
            WorkshopBar::keys(ui, state);
            EditorPanels::keys(ui, texts, state, library);
        }
        if answer == Some(WorkshopAnswer::Save) {
            return Some(workshop.save(library));
        }
        if answer == Some(WorkshopAnswer::Leave) || wants_library {
            if !workshop.is_changed() {
                return Some(None);
            }
            workshop.asks = true;
        }
        if !workshop.asks {
            return None;
        }
        let answer = YuragiDialog {
            title: texts.library_question,
            message: &texts.library_question_message(&workshop.name),
            accept: texts.library_save,
            decline: texts.editor_discard,
            cancel: texts.common_cancel,
        }
        .show(ui.ctx())?;
        workshop.asks = false;
        match answer {
            YuragiDialogAnswer::Accept => Some(workshop.save(library)),
            YuragiDialogAnswer::Decline => Some(None),
            YuragiDialogAnswer::Cancel => None,
        }
    }
}
