use std::path::PathBuf;

use egui::{Context, Theme, Ui, ViewportCommand};

use super::AppScreen;
use crate::core::config::AppEnvironment;
use crate::core::platform::FileKind;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiBrand, YuragiMotion, YuragiTypography};
use crate::features::editor::{
    DocumentAction, DocumentState, EditorAction, EditorScreen, EditorState, LearnAction,
    LearnScreen, LibraryAction, LibraryPage, LibraryState, Workshop,
};
use crate::features::gallery::{GalleryAction, GalleryScreen};
use crate::features::settings::{Motion, SettingsMenu, SettingsState, ShortcutsEditor};
use crate::features::updates::UpdateDesk;
use crate::features::welcome::{WelcomeAction, WelcomeScreen};

/// The whole app: which screen shows, with the theme and language chosen.
pub struct YuragiApp {
    environment: AppEnvironment,
    screen: AppScreen,
    /// Where the library goes back to.
    before_library: AppScreen,
    before_learn: AppScreen,
    pub(super) settings: SettingsState,
    gallery: GalleryScreen,
    pub(super) editor: EditorScreen,
    pub(super) updates: UpdateDesk,
    /// The window of the updates was there in the last picture.
    pub(super) tells_update: bool,
    /// The one the window has now.
    title: String,
}

impl YuragiApp {
    #[must_use]
    pub fn new(
        ctx: &Context,
        settings: SettingsState,
        document: DocumentState,
        library: LibraryState,
        environment: AppEnvironment,
    ) -> Self {
        YuragiTypography::install(ctx);
        let mut app = Self {
            environment,
            screen: AppScreen::default(),
            before_library: AppScreen::default(),
            before_learn: AppScreen::default(),
            settings,
            gallery: GalleryScreen::default(),
            editor: EditorScreen::new(document, library),
            updates: UpdateDesk::default(),
            tells_update: false,
            title: YuragiBrand::NAME.to_owned(),
        };
        app.apply_theme(ctx);
        if app.editor.recover() {
            app.screen = AppScreen::Editor;
        }
        app
    }

    /// With the panels where they were the last time.
    #[must_use]
    pub const fn screen(&self) -> AppScreen {
        self.screen
    }

    #[must_use]
    pub const fn settings(&self) -> &SettingsState {
        &self.settings
    }

    #[must_use]
    pub const fn editor(&self) -> &EditorState {
        self.editor.state()
    }

    pub const fn editor_mut(&mut self) -> &mut EditorState {
        self.editor.state_mut()
    }

    #[must_use]
    pub const fn document(&self) -> &DocumentState {
        self.editor.document()
    }

    #[must_use]
    pub const fn library(&self) -> &LibraryState {
        self.editor.library()
    }

    #[must_use]
    pub const fn library_page(&self) -> &LibraryPage {
        self.editor.page()
    }

    #[must_use]
    pub const fn workshop(&self) -> Option<&Workshop> {
        self.editor.workshop()
    }

    pub const fn workshop_mut(&mut self) -> Option<&mut Workshop> {
        self.editor.workshop_mut()
    }

    pub const fn library_mut(&mut self) -> &mut LibraryState {
        self.editor.library_mut()
    }

    /// Opens a file, as when it is double-clicked in a folder. A photo goes to
    /// the diagram that is open, and widgets to the library.
    pub fn open_file(&mut self, ctx: &Context, path: PathBuf) {
        match FileKind::of(&path) {
            Some(FileKind::Library) => {
                self.open_library();
                self.editor.library_mut().bring(&path);
                return;
            }
            Some(FileKind::Textures) => {
                self.editor.library_mut().bring_pack(&path);
                return;
            }
            Some(FileKind::Picture) => {
                self.editor.drop_picture(ctx, path);
                if self.screen == AppScreen::Workshop {
                    return;
                }
            }
            Some(FileKind::Sound) => {
                self.editor.drop_sound(ctx, path);
                if self.screen == AppScreen::Workshop {
                    return;
                }
            }
            _ => {
                self.editor.request(ctx, DocumentAction::OpenFile(path));
                if self.editor.workshop().is_some() {
                    return;
                }
            }
        }
        self.screen = AppScreen::Editor;
    }

    fn open_learn(&mut self) {
        self.editor.state_mut().quiet();
        self.before_learn = self.screen;
        self.screen = AppScreen::Learn;
    }

    fn open_library(&mut self) {
        if self.screen == AppScreen::Workshop {
            return;
        }
        if self.screen != AppScreen::Library {
            self.editor.state_mut().quiet();
            self.before_library = self.screen;
            self.screen = AppScreen::Library;
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.apply_theme(ui.ctx());
        let texts = self.settings.language().texts();
        self.answer_window(ui.ctx());
        let is_editor = self.screen == AppScreen::Editor;
        let settings = |ui: &mut Ui| {
            if is_editor {
                SettingsMenu::show(ui, &mut self.settings);
            } else {
                SettingsMenu::show_apart(ui, &mut self.settings);
            }
        };
        match self.screen {
            AppScreen::Welcome => {
                let has_gallery = self.environment.has_gallery();
                let mut is_open = false;
                let below = |ui: &mut Ui| is_open = self.editor.show_starts(ui, texts);
                let action = WelcomeScreen::show(ui, texts, has_gallery, settings, below);
                if is_open {
                    self.screen = AppScreen::Editor;
                }
                match action {
                    Some(WelcomeAction::Start) => self.screen = AppScreen::Editor,
                    Some(WelcomeAction::Open) => {
                        self.screen = AppScreen::Editor;
                        self.editor.request(ui.ctx(), DocumentAction::Open);
                    }
                    Some(WelcomeAction::OpenLibrary) => self.open_library(),
                    Some(WelcomeAction::Learn) => self.open_learn(),
                    Some(WelcomeAction::OpenGallery) => self.screen = AppScreen::Gallery,
                    None => {}
                }
            }
            AppScreen::Editor => {
                let action = self.editor.show(ui, texts, settings);
                let wants_more = self.editor.guide(ui.ctx(), texts);
                match action {
                    Some(EditorAction::Leave) => {
                        self.editor.state_mut().quiet();
                        self.screen = AppScreen::Welcome;
                    }
                    Some(EditorAction::OpenLibrary) => self.open_library(),
                    Some(EditorAction::Learn) => self.open_learn(),
                    None if wants_more => self.open_learn(),
                    None => {}
                }
            }
            AppScreen::Learn => match LearnScreen::show(ui, texts, settings) {
                Some(LearnAction::Leave) => self.screen = self.before_learn,
                Some(LearnAction::Start(lesson)) => {
                    self.screen = AppScreen::Editor;
                    self.editor.learn(ui.ctx(), lesson);
                }
                None => {}
            },
            AppScreen::Library => match self.editor.show_library(ui, texts, settings) {
                Some(LibraryAction::Leave) => self.screen = self.before_library,
                Some(LibraryAction::Use(_)) => self.screen = AppScreen::Editor,
                Some(LibraryAction::Edit(_) | LibraryAction::New) => {
                    self.screen = AppScreen::Workshop;
                }
                Some(LibraryAction::Export(_)) | None => {}
            },
            AppScreen::Workshop => {
                if self.editor.show_workshop(ui, texts) {
                    self.screen = AppScreen::Library;
                }
            }
            AppScreen::Gallery => match self.gallery.show(ui, texts, settings) {
                Some(GalleryAction::Leave) => self.screen = AppScreen::Welcome,
                None => {}
            },
        }
        if YuragiKeys::pressed(ui, YuragiAction::Shortcuts) {
            self.settings.open_shortcuts();
        }
        ShortcutsEditor::show(ui.ctx(), &mut self.settings);
        self.editor.update(ui.ctx(), self.settings.language().texts());
        self.update_app(ui.ctx());
    }

    /// Files dropped on the window, and the person who closes it.
    fn answer_window(&mut self, ctx: &Context) {
        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        for path in dropped.iter().map(|file| file.path().to_owned()) {
            self.open_file(ctx, path);
        }
        let closes = ctx.input(|input| input.viewport().close_requested());
        if closes && !self.editor.document().is_closing() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.editor.request(ctx, DocumentAction::Close);
        }
        let name = self.editor.document().name();
        let title = YuragiBrand::window_title(name.as_deref());
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    fn apply_theme(&self, ctx: &Context) {
        let system_is_dark = ctx.system_theme() == Some(Theme::Dark);
        self.settings.appearance().theme(system_is_dark).apply(ctx);
        self.settings.keys().install(ctx);
        self.settings.language().texts().use_in(ctx);
        YuragiMotion::set_reduced(ctx, self.settings.motion() == Motion::Reduced);
    }
}

impl eframe::App for YuragiApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.finish();
    }
}
