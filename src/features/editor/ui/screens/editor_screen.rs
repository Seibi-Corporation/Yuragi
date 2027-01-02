use std::path::PathBuf;

use egui::{CentralPanel, Context, Ui, ViewportCommand};

use super::super::super::data::models::Lesson;
use super::super::super::data::services::PictureSource;
use super::super::state::{
    DeskState, DocumentAction, DocumentState, EditorState, LibraryPage, LibraryState, RecordDesk,
    RecordStage, Wanted, Workshop,
};
use super::super::widgets::{
    CubePainter, DocumentKeys, DocumentToast, EditorToolbar, ExportLooks, FilmCamera, FilmOrder,
    LessonGuide, RecordStrip, SaveQuestion, ShowCanvas, StartCards, StatusBar, StillCamera,
    TechPainter, VersionsWindow, page_tabs,
};
use super::editor_panels::{EditorPanels, Side};
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};

/// What the person asked for. The app decides where it leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    Leave,
    OpenLibrary,
    Learn,
}

/// The canvas with its panels, and the file it comes from.
pub struct EditorScreen {
    pub(super) state: EditorState,
    pub(super) document: DocumentState,
    pub(super) library: LibraryState,
    /// Where the panels are.
    pub(super) desk: DeskState,
    shows_background: bool,
    pub(super) recording: RecordDesk,
    pub(super) page: LibraryPage,
    /// The widget that is being drawn.
    pub(super) workshop: Option<Workshop>,
}

impl EditorScreen {
    #[must_use]
    pub fn new(document: DocumentState, library: LibraryState) -> Self {
        Self {
            state: EditorState::default(),
            document,
            library,
            desk: DeskState::default(),
            shows_background: false,
            recording: RecordDesk::default(),
            page: LibraryPage::default(),
            workshop: None,
        }
    }

    #[must_use]
    pub const fn desk(&self) -> &DeskState {
        &self.desk
    }

    pub const fn desk_mut(&mut self) -> &mut DeskState {
        &mut self.desk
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

    /// The last diagrams, and the ones to start from. Says if one was opened.
    pub fn show_starts(&mut self, ui: &mut Ui, texts: &YuragiTexts) -> bool {
        let action = StartCards::show(ui, texts, &mut self.document);
        action.is_some_and(|action| {
            self.request(ui.ctx(), action);
            true
        })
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
                let order = FilmOrder::of(ctx, state, texts);
                state.video.start(FilmCamera::start(ctx, order, path));
            }
            Some((Wanted::Recording, path)) => self.recording.begin_soon(ctx, path),
            Some((Wanted::Export(_), path)) => {
                let state = self.canvas();
                if let Some(order) = state.exporting.take_order() {
                    let looks = ExportLooks::of(ctx, texts);
                    state.video.start(StillCamera::start(ctx, order, looks, path));
                }
            }
            Some((Wanted::BringWidgets, path)) => self.library.bring(&path),
            Some((Wanted::Table, path)) => self.canvas().bring_table(&path),
            Some((Wanted::Logos, path)) => self.library.bring_logos(&path),
            Some((Wanted::Logo, path)) => self.library.bring_logo(&path),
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
        self.canvas().exporting.name = self.document.name();
        if let Some((kind, name)) = self.canvas().exporting.take_wish() {
            self.document.ask(ctx, Wanted::Export(kind), &name);
        }
        self.record(ctx, texts);
        if let Some(order) = self.canvas().exporting.take_copy() {
            let looks = ExportLooks::of(ctx, texts);
            self.canvas().exporting.copy(ctx, move || StillCamera::copy(&order, &looks));
        }
        if let Some(wanted) = self.library.go_on() {
            self.document.ask(ctx, wanted, "");
        }
        TechPainter::use_pack(ctx, self.library.logos.pack());
        CubePainter::use_pack(ctx, self.library.textures.pack());
        let now = ctx.input(|input| input.time);
        self.canvas().follow_table(ctx, now);
        if self.canvas().live.take_wish() {
            self.document.ask(ctx, Wanted::Table, "");
        }
        if self.canvas().arrivals.take_wish() {
            self.document.ask(ctx, Wanted::Picture, "");
        }
        if self.document.question().is_some()
            && let Some(answer) = SaveQuestion::show(ctx, texts, &self.document)
        {
            self.document.answer(ctx, &mut self.state, answer);
        }
        VersionsWindow::show(ctx, texts, &mut self.document, &mut self.state);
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
        let Self { state, document, library, desk, shows_background, recording, .. } = self;
        if state.show().is_some() {
            CentralPanel::no_frame().show(ui, |ui| ShowCanvas::show(ui, texts, state));
            return None;
        }
        let panels = EditorPanels::new(ui.ctx(), state, library);
        let now = ui.input(|input| input.time);
        let is_recording = recording.stage(now) != RecordStage::Nothing;
        if state.player().is_some() {
            if is_recording {
                panels.recording(ui, |ui| RecordStrip::show(ui, texts, recording, &mut state.room));
            }
            panels.play(ui, texts, state);
            return None;
        }
        let leaves = panels.top(ui, |ui| {
            EditorToolbar::show(ui, texts, state, document, shows_background, settings)
        });
        panels.bottom(ui, |ui| StatusBar::show(ui, texts, state, desk, document));
        if is_recording {
            panels.recording(ui, |ui| RecordStrip::show(ui, texts, recording, &mut state.room));
        }
        if state.diagram().pages().len() > 1 {
            panels.pages(ui, |ui| page_tabs(ui, texts, state));
        }
        let side = if *shows_background { Side::Background } else { Side::Nothing };
        let wants_library = panels.show(ui, texts, state, library, desk, side);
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
            EditorPanels::keys(ui, texts, state, library);
        }
        let opens = wants_library.then_some(EditorAction::OpenLibrary);
        leaves.then_some(EditorAction::Leave).or(opens)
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
