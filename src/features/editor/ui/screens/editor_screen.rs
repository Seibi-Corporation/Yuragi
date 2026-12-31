use std::path::PathBuf;

use egui::{CentralPanel, Context, Frame, Panel, Stroke, Ui, ViewportCommand};

use super::super::super::data::services::PictureSource;
use super::super::state::{
    DocumentAction, DocumentState, EditorState, Habits, LibraryPage, LibraryState, Wanted,
};
use super::super::widgets::{
    AnimationEditor, BackgroundPanel, BlocksPanel, Canvas, CurveEditor, DocumentKeys,
    DocumentToast, DropHint, EditorToolbar, Inspector, PlayBar, PlayCanvas, SaveQuestion,
    ShapesPanel, Shortcuts, StatusBar,
};
use super::library_screen::{LibraryAction, LibraryScreen};
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiBorders, YuragiColors, YuragiSizes, YuragiSpacing};

/// What the person asked for. The app decides where it leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    Leave,
    OpenLibrary,
}

/// The canvas with its panels, and the file it comes from.
pub struct EditorScreen {
    state: EditorState,
    document: DocumentState,
    library: LibraryState,
    shows_background: bool,
    page: LibraryPage,
}

impl EditorScreen {
    #[must_use]
    pub fn new(document: DocumentState, library: LibraryState) -> Self {
        Self {
            state: EditorState::default(),
            document,
            library,
            shows_background: false,
            page: LibraryPage::default(),
        }
    }

    #[must_use]
    pub const fn state(&self) -> &EditorState {
        &self.state
    }

    pub const fn state_mut(&mut self) -> &mut EditorState {
        &mut self.state
    }

    #[must_use]
    pub const fn document(&self) -> &DocumentState {
        &self.document
    }

    #[must_use]
    pub const fn library(&self) -> &LibraryState {
        &self.library
    }

    #[must_use]
    pub const fn page(&self) -> &LibraryPage {
        &self.page
    }

    pub const fn library_mut(&mut self) -> &mut LibraryState {
        &mut self.library
    }

    /// Brings back the work of a surprise close. Says if there was some.
    pub fn recover(&mut self) -> bool {
        self.document.recover(&mut self.state)
    }

    pub fn request(&mut self, ctx: &Context, action: DocumentAction) {
        self.document.request(ctx, &mut self.state, action);
    }

    /// Photos dropped on the window. They land under the pointer.
    pub fn drop_picture(&mut self, ctx: &Context, path: PathBuf) {
        let camera = &self.state.camera;
        let place = ctx.pointer_latest_pos().filter(|place| camera.view().contains(*place));
        let place = place.map(|place| camera.to_diagram(place));
        self.state.arrivals.bring(ctx, PictureSource::File(path), place);
    }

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
        action
    }

    /// Goes on with files and questions, also while another screen shows.
    pub fn update(&mut self, ctx: &Context, texts: &YuragiTexts) {
        let found = self.document.update(ctx, &mut self.state, texts.editor_untitled);
        match found {
            Some((Wanted::Picture, path)) => {
                self.state.arrivals.bring(ctx, PictureSource::File(path), None);
            }
            Some((Wanted::BringWidgets, path)) => self.library.bring(&path),
            Some((Wanted::ShareWidgets, path)) => {
                let shown = self.library.found(&self.page.search, self.page.group.as_deref());
                self.library.share(&path, &shown);
            }
            None => {}
        }
        if let Some(failure) = self.state.receive_pictures() {
            self.document.fail(failure);
        }
        if self.state.arrivals.take_wish() {
            self.document.ask(ctx, Wanted::Picture, "");
        }
        if self.document.question().is_some()
            && let Some(answer) = SaveQuestion::show(ctx, texts, &self.document)
        {
            self.document.answer(ctx, &mut self.state, answer);
        }
        if self.document.is_closing() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    /// `settings` draws the button of the settings, which are another feature.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        texts: &YuragiTexts,
        settings: impl FnOnce(&mut Ui),
    ) -> Option<EditorAction> {
        let Self { state, document, library, shows_background, .. } = self;
        if !state.stage.habits.is_of(library.gestures(), library.animations()) {
            state.stage.habits = Habits::of(library.gestures(), library.animations());
        }
        let colors = YuragiColors::of(ui.ctx());
        let panel = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.divider))
            .inner_margin(YuragiSpacing::GAP_8);
        if state.player().is_some() {
            Panel::top("editor_play_bar")
                .show_separator_line(false)
                .frame(panel)
                .show(ui, |ui| PlayBar::show(ui, texts, state));
            CentralPanel::no_frame().show(ui, |ui| PlayCanvas::show(ui, texts, state));
            return None;
        }
        let leaves = Panel::top("editor_toolbar")
            .show_separator_line(false)
            .frame(panel)
            .show(ui, |ui| {
                EditorToolbar::show(ui, texts, state, document, shows_background, settings)
            })
            .inner;
        Panel::bottom("editor_status")
            .show_separator_line(false)
            .frame(panel)
            .show(ui, |ui| StatusBar::show(ui, texts, state, document));
        let wants_library = Panel::left("editor_shapes")
            .exact_size(YuragiSizes::SHAPES_PANEL)
            .resizable(false)
            .show_separator_line(false)
            .frame(panel)
            .show(ui, |ui| ShapesPanel::show(ui, texts, state, library))
            .inner;
        // Only when it has something to say: the canvas keeps its corner, so
        // nothing on it moves when the panel comes and goes.
        let shows_selection = !state.selection().is_empty();
        if state.blocks().is_open {
            let most = ui.ctx().content_rect().width() * YuragiSizes::BLOCKS_MOST;
            Panel::right("editor_blocks")
                .exact_size(YuragiSizes::BLOCKS.min(most))
                .resizable(false)
                .show_separator_line(false)
                .frame(panel)
                .show(ui, |ui| BlocksPanel::show(ui, texts, state, library));
        } else if shows_selection || *shows_background {
            Panel::right("editor_inspector")
                .exact_size(YuragiSizes::INSPECTOR)
                .resizable(false)
                .show_separator_line(false)
                .frame(panel.inner_margin(YuragiSpacing::GAP_12))
                .show(ui, |ui| {
                    if shows_selection {
                        Inspector::show(ui, texts, state, library);
                    } else {
                        BackgroundPanel::show(ui, texts, state);
                    }
                });
        }
        CentralPanel::default()
            .frame(Frame::new().fill(colors.background))
            .show(ui, |ui| Canvas::show(ui, texts, state));
        if ui.input(|input| !input.raw.hovered_files.is_empty()) {
            DropHint::show(ui, texts, state.camera.view());
        }
        DocumentToast::show(ui.ctx(), texts, document, library, state.camera.view());
        CurveEditor::show(ui.ctx(), texts, state, library);
        AnimationEditor::show(ui.ctx(), texts, state, library);
        // A window over everything keeps the keys for itself.
        if ui.memory(egui::Memory::top_modal_layer).is_none() {
            if YuragiKeys::pressed(ui, YuragiAction::Animations) {
                state.edit_animation(None, texts);
            }
            if YuragiKeys::pressed(ui, YuragiAction::Blocks) {
                state.toggle_blocks();
            }
            if YuragiKeys::pressed(ui, YuragiAction::Library) {
                return Some(EditorAction::OpenLibrary);
            }
            DocumentKeys::answer(ui, state, document);
            Shortcuts::answer(ui, state);
        }
        let opens = wants_library.then_some(EditorAction::OpenLibrary);
        leaves.then_some(EditorAction::Leave).or(opens)
    }
}
