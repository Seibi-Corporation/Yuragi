use std::path::PathBuf;

use egui::{CentralPanel, Context, Ui, ViewportCommand};

use super::super::super::data::models::Lesson;
use super::super::super::data::services::PictureSource;
use super::super::state::{
    DocumentAction, DocumentState, EditorState, LibraryAction, LibraryPage, LibraryState, Wanted,
    Workshop,
};
use super::super::widgets::{
    CubePainter, DocumentKeys, DocumentToast, EditorToolbar, FilmCamera, FilmOrder, LessonGuide,
    SaveQuestion, ShowCanvas, StatusBar,
};
use super::editor_panels::{EditorPanels, Side};
use super::library_screen::LibraryScreen;
use super::workshop_screen::WorkshopScreen;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::YuragiTheme;
use crate::core::video::VideoSize;

/// What the person asked for. The app decides where it leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    Leave,
    OpenLibrary,
    Learn,
}

/// The canvas with its panels, and the file it comes from.
pub struct EditorScreen {
    state: EditorState,
    document: DocumentState,
    library: LibraryState,
    shows_background: bool,
    page: LibraryPage,
    /// The widget that is being drawn.
    workshop: Option<Workshop>,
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
            workshop: None,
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
        // First the widget that would be lost.
        if let Some(workshop) = self.workshop.as_mut().filter(|workshop| workshop.is_changed()) {
            workshop.asks = true;
            return;
        }
        self.leave_workshop();
        self.document.request(ctx, &mut self.state, action);
    }

    /// Photos dropped on the window. They land under the pointer.
    pub fn drop_picture(&mut self, ctx: &Context, path: PathBuf) {
        let canvas = self.canvas();
        let camera = &canvas.camera;
        let place = ctx.pointer_latest_pos().filter(|place| camera.view().contains(*place));
        let place = place.map(|place| camera.to_diagram(place));
        canvas.arrivals.bring(ctx, PictureSource::File(path), place);
    }

    /// A sound goes to the timeline, at the moment that is seen.
    pub fn drop_sound(&mut self, ctx: &Context, path: PathBuf) {
        let time = self.state.reel.time;
        self.state.room.bring(ctx, path, time);
    }

    /// Starts a lesson on an empty sheet, after asking about what is not saved.
    pub fn learn(&mut self, ctx: &Context, lesson: Lesson) {
        let kept = self.library.widgets().len();
        self.document.request(ctx, &mut self.state, DocumentAction::Learn(lesson, kept));
    }

    /// Goes with the person in a lesson. Says if they want another one.
    pub fn guide(&mut self, ctx: &Context, texts: &YuragiTexts) -> bool {
        LessonGuide::show(ctx, texts, &mut self.state, &self.library)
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

    /// Goes on with files and questions, also while another screen shows.
    pub fn update(&mut self, ctx: &Context, texts: &'static YuragiTexts) {
        let found = self.document.update(ctx, &mut self.state, texts.editor_untitled);
        match found {
            Some((Wanted::Picture, path)) => {
                self.canvas().arrivals.bring(ctx, PictureSource::File(path), None);
            }
            Some((Wanted::Sound, path)) => {
                let time = self.state.reel.time;
                self.canvas().room.bring_wanted(ctx, path, time);
            }
            Some((Wanted::Video, path)) => {
                let state = self.canvas();
                let order = FilmOrder {
                    diagram: state.diagram().clone(),
                    theme: YuragiTheme::current(ctx),
                    texts,
                    size: VideoSize::FULL,
                    quality: state.video.quality,
                    pack: CubePainter::pack(ctx),
                };
                state.video.start(FilmCamera::start(ctx, order, path));
            }
            Some((Wanted::BringWidgets, path)) => self.library.bring(&path),
            Some((Wanted::Textures, path)) => self.library.bring_textures(&path),
            Some((Wanted::ShareWidgets, path)) => {
                let shown = self.library.found(&self.page.search, self.page.group.as_deref());
                self.library.share(&path, &shown);
            }
            None => {}
        }
        if let Some(failure) = self.canvas().receive_pictures() {
            self.document.fail(failure);
        }
        if let Some(failure) = self.canvas().receive_sounds() {
            self.document.fail(failure);
        }
        if self.canvas().room.take_wish() {
            self.document.ask(ctx, Wanted::Sound, "");
        }
        if self.canvas().video.take_wish() {
            let name = self.document.name();
            let name = name.as_deref().unwrap_or(texts.video_save_name);
            self.document.ask(ctx, Wanted::Video, name);
        }
        if self.library.textures.take_wish() {
            self.document.ask(ctx, Wanted::Textures, "");
        }
        CubePainter::use_pack(ctx, self.library.textures.pack());
        if self.canvas().arrivals.take_wish() {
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
        if state.show().is_some() {
            CentralPanel::no_frame().show(ui, |ui| ShowCanvas::show(ui, texts, state));
            return None;
        }
        let panels = EditorPanels::new(ui.ctx(), state, library);
        if state.player().is_some() {
            panels.play(ui, texts, state);
            return None;
        }
        let leaves = panels.top(ui, |ui| {
            EditorToolbar::show(ui, texts, state, document, shows_background, settings)
        });
        panels.bottom(ui, |ui| StatusBar::show(ui, texts, state, document));
        let side = if *shows_background { Side::Background } else { Side::Nothing };
        let wants_library = panels.show(ui, texts, state, library, side);
        DocumentToast::show(ui.ctx(), texts, document, library, state.camera.view());
        // A window over everything keeps the keys for itself.
        if ui.memory(egui::Memory::top_modal_layer).is_none() {
            if YuragiKeys::pressed(ui, YuragiAction::Library) {
                return Some(EditorAction::OpenLibrary);
            }
            if YuragiKeys::pressed(ui, YuragiAction::Learn) {
                return Some(EditorAction::Learn);
            }
            DocumentKeys::answer(ui, state, document);
            EditorPanels::keys(ui, texts, state);
        }
        let opens = wants_library.then_some(EditorAction::OpenLibrary);
        leaves.then_some(EditorAction::Leave).or(opens)
    }

    /// The table of a widget. Says when the person is done with it.
    /// The speakers go with who is drawing.
    fn enter(&mut self, mut workshop: Workshop) {
        self.state.quiet();
        workshop.state.room = std::mem::take(&mut self.state.room);
        self.workshop = Some(workshop);
    }

    fn leave_workshop(&mut self) {
        if let Some(workshop) = self.workshop.take() {
            self.state.room = workshop.state.room;
        }
    }

    pub fn show_workshop(&mut self, ui: &mut Ui, texts: &YuragiTexts) -> bool {
        let Self { state, workshop, document, library, page, .. } = self;
        let Some(open) = workshop else { return true };
        let is_done = WorkshopScreen::show(ui, texts, open, library, document);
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

    #[must_use]
    pub const fn workshop(&self) -> Option<&Workshop> {
        self.workshop.as_ref()
    }

    pub const fn workshop_mut(&mut self) -> Option<&mut Workshop> {
        self.workshop.as_mut()
    }

    /// The canvas that is in use: the one of the widget, or the diagram.
    const fn canvas(&mut self) -> &mut EditorState {
        match &mut self.workshop {
            Some(workshop) => &mut workshop.state,
            None => &mut self.state,
        }
    }
}
