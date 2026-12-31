use egui::{Key, Vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use yuragi::app::{AppScreen, YuragiApp};
use yuragi::core::config::AppEnvironment;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::{AppSettings, Appearance, SettingsState};

use super::fake_settings::FakeSettings;
use super::sample_diagram::draw_sample;

/// The app in a window of a test.
pub type AppHarness = Harness<'static, YuragiApp>;

/// How the window is: size, scale, theme and language.
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    pub size: Vec2,
    pub scale: f32,
    pub appearance: Appearance,
    pub language: AppLanguage,
    pub environment: AppEnvironment,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            size: Vec2::new(1024.0, 640.0),
            scale: 1.0,
            appearance: Appearance::Light,
            language: AppLanguage::English,
            environment: AppEnvironment::Dev,
        }
    }
}

impl Scene {
    pub fn open(self) -> AppHarness {
        self.open_with(FakeSettings::default())
    }

    pub fn open_with(self, repository: FakeSettings) -> AppHarness {
        *repository.stored.borrow_mut() =
            AppSettings { appearance: self.appearance, language: Some(self.language) };
        let mut harness = Harness::builder()
            .with_size(self.size)
            .with_pixels_per_point(self.scale)
            // As in a real window: two clicks have to fit in a double click.
            .with_step_dt(1.0 / 30.0)
            .with_max_steps(200)
            .wgpu()
            .build_eframe(move |cc| {
                let settings = SettingsState::load(Box::new(repository));
                YuragiApp::new(&cc.egui_ctx, settings, self.environment)
            });
        harness.run();
        harness
    }

    pub fn open_gallery(self) -> AppHarness {
        self.press(self.language.texts().welcome_open_gallery, AppScreen::Gallery)
    }

    pub fn open_editor(self) -> AppHarness {
        self.press(self.language.texts().welcome_start, AppScreen::Editor)
    }

    /// The canvas with something drawn and nothing selected.
    pub fn open_sample(self) -> AppHarness {
        let mut harness = self.open_editor();
        draw_sample(harness.state_mut().editor_mut());
        harness.run();
        harness
    }

    /// The same, with the first shape selected.
    pub fn open_selected(self) -> AppHarness {
        let mut harness = self.open_editor();
        let [first, _] = draw_sample(harness.state_mut().editor_mut());
        harness.state_mut().editor_mut().select([first]);
        harness.run();
        harness
    }

    /// With the keyboard: in a small window the button starts out of view.
    fn press(self, label: &str, screen: AppScreen) -> AppHarness {
        let mut harness = self.open();
        harness.get_by_label(label).focus();
        harness.run();
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(harness.state().screen(), screen);
        // What was focused is gone: the keyboard starts again.
        harness.run();
        harness
    }
}
