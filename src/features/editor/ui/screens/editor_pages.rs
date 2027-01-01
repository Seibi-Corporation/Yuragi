use egui::Ui;

use super::super::state::{LibraryAction, Workshop};
use super::EditorScreen;
use super::library_screen::LibraryScreen;
use super::workshop_screen::WorkshopScreen;
use crate::core::l10n::YuragiTexts;

/// What takes the place of the canvas: the page of the widgets, and the table
/// where one is drawn.
impl EditorScreen {
    /// The page of the widgets, in the place of the canvas. A widget that is
    /// used goes to the diagram.
    pub fn show_library(
        &mut self,
        ui: &mut Ui,
        texts: &YuragiTexts,
        settings: impl FnOnce(&mut Ui),
    ) -> Option<LibraryAction> {
        let Self { state, document, library, page, .. } = self;
        let action = LibraryScreen::show(ui, texts, page, library, document, settings);
        if let Some(LibraryAction::Use(index)) = action
            && let Some(widget) = library.widgets().get(index)
        {
            state.use_widget(&widget.content);
        }
        match action {
            Some(LibraryAction::Edit(index)) => {
                if let Some(workshop) = Workshop::open(library, index) {
                    self.enter(workshop);
                }
            }
            Some(LibraryAction::New) => self.enter(Workshop::new(texts.library_new)),
            _ => {}
        }
        action
    }

    /// The table of a widget. Says when the person is done with it.
    /// The speakers go with who is drawing.
    fn enter(&mut self, mut workshop: Workshop) {
        self.state.quiet();
        workshop.state.room = std::mem::take(&mut self.state.room);
        self.workshop = Some(workshop);
    }

    pub(super) fn leave_workshop(&mut self) {
        if let Some(workshop) = self.workshop.take() {
            self.state.room = workshop.state.room;
        }
    }

    pub fn show_workshop(&mut self, ui: &mut Ui, texts: &YuragiTexts) -> bool {
        let Self { state, workshop, document, library, desk, page, .. } = self;
        let Some(open) = workshop else { return true };
        let is_done = WorkshopScreen::show(ui, texts, open, library, desk, document);
        if is_done.is_some() {
            state.room = std::mem::take(&mut open.state.room);
            *workshop = None;
        }
        // A new one opens its card, to give it a name and a group.
        if let Some(Some(index)) = is_done
            && let Some(widget) = library.widgets().get(index)
        {
            page.open(index, widget);
        }
        is_done.is_some()
    }
}
