use egui::{Key, Vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use yuragi::app::{AppScreen, YuragiApp};
use yuragi::core::config::AppEnvironment;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::{AppSettings, Appearance, SettingsState};

use super::fake_settings::FakeSettings;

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
            .wgpu()
            .build_eframe(move |cc| {
                let settings = SettingsState::load(Box::new(repository));
                YuragiApp::new(&cc.egui_ctx, settings, self.environment)
            });
        harness.run();
        harness
    }

    pub fn open_gallery(self) -> AppHarness {
        let mut harness = self.open();
        // With the keyboard: in a small window the button starts out of view.
        harness.get_by_label(self.language.texts().welcome_open_gallery).focus();
        harness.run();
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(harness.state().screen(), AppScreen::Gallery);
        harness
    }
}
