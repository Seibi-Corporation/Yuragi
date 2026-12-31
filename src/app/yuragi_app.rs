use egui::{Context, Theme, Ui};

use super::AppScreen;
use crate::core::config::AppEnvironment;
use crate::core::theme::YuragiTypography;
use crate::features::editor::{EditorAction, EditorScreen, EditorState};
use crate::features::gallery::{GalleryAction, GalleryScreen};
use crate::features::settings::{SettingsControls, SettingsState};
use crate::features::welcome::{WelcomeAction, WelcomeScreen};

/// The whole app: which screen shows, with the theme and language chosen.
pub struct YuragiApp {
    environment: AppEnvironment,
    screen: AppScreen,
    settings: SettingsState,
    gallery: GalleryScreen,
    editor: EditorState,
}

impl YuragiApp {
    #[must_use]
    pub fn new(ctx: &Context, settings: SettingsState, environment: AppEnvironment) -> Self {
        YuragiTypography::install(ctx);
        let app = Self {
            environment,
            screen: AppScreen::default(),
            settings,
            gallery: GalleryScreen::default(),
            editor: EditorState::default(),
        };
        app.apply_theme(ctx);
        app
    }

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
        &self.editor
    }

    pub const fn editor_mut(&mut self) -> &mut EditorState {
        &mut self.editor
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.apply_theme(ui.ctx());
        let texts = self.settings.language().texts();
        let settings = |ui: &mut Ui| SettingsControls::show(ui, &mut self.settings);
        match self.screen {
            AppScreen::Welcome => {
                let has_gallery = self.environment.has_gallery();
                match WelcomeScreen::show(ui, texts, has_gallery, settings) {
                    Some(WelcomeAction::Start) => self.screen = AppScreen::Editor,
                    Some(WelcomeAction::OpenGallery) => self.screen = AppScreen::Gallery,
                    None => {}
                }
            }
            AppScreen::Editor => match EditorScreen::show(ui, texts, &mut self.editor) {
                Some(EditorAction::Leave) => self.screen = AppScreen::Welcome,
                None => {}
            },
            AppScreen::Gallery => match self.gallery.show(ui, texts, settings) {
                Some(GalleryAction::Leave) => self.screen = AppScreen::Welcome,
                None => {}
            },
        }
    }

    fn apply_theme(&self, ctx: &Context) {
        let system_is_dark = ctx.system_theme() == Some(Theme::Dark);
        self.settings.appearance().theme(system_is_dark).apply(ctx);
    }
}

impl eframe::App for YuragiApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
