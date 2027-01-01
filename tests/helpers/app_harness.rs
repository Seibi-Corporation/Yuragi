use egui::{Key, Vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use yuragi::app::{AppScreen, YuragiApp};
use yuragi::core::config::AppEnvironment;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Animation, CurveTarget, DocumentState, InspectorPart, LibraryState, Recipe, Widget, WorkDraft,
};
use yuragi::features::settings::{AppSettings, Appearance, Motion, SettingsState};

use super::fake_files::FakeFiles;
use super::fake_settings::FakeSettings;
use super::fake_sound::FakeSound;
use super::fake_widgets::FakeWidgets;
use super::sample_circuit::draw_circuit;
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
    pub motion: Motion,
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            size: Vec2::new(1024.0, 640.0),
            scale: 1.0,
            appearance: Appearance::Light,
            language: AppLanguage::English,
            environment: AppEnvironment::Dev,
            // Still, so a screen can come to rest.
            motion: Motion::Reduced,
        }
    }
}

impl Scene {
    pub fn open(self) -> AppHarness {
        self.open_with(FakeSettings::default())
    }

    pub fn open_with(self, repository: FakeSettings) -> AppHarness {
        self.open_all(repository, FakeFiles::default(), FakeWidgets::default())
    }

    pub fn open_files(self, files: FakeFiles) -> AppHarness {
        self.open_all(FakeSettings::default(), files, FakeWidgets::default())
    }

    pub fn open_all(
        self,
        repository: FakeSettings,
        files: FakeFiles,
        widgets: FakeWidgets,
    ) -> AppHarness {
        *repository.stored.borrow_mut() = AppSettings {
            appearance: self.appearance,
            language: Some(self.language),
            motion: self.motion,
            ..AppSettings::default()
        };
        let mut harness = Harness::builder()
            .with_size(self.size)
            .with_pixels_per_point(self.scale)
            // As in a real window: two clicks have to fit in a double click.
            .with_step_dt(1.0 / 30.0)
            .with_max_steps(200)
            .wgpu()
            .build_eframe(move |cc| {
                let settings = SettingsState::load(Box::new(repository));
                let document = DocumentState::new(Box::new(files.clone()), Box::new(files));
                let library = LibraryState::load(Box::new(widgets));
                YuragiApp::new(&cc.egui_ctx, settings, document, library, self.environment)
                    .with_sound(FakeSound::default().room())
            });
        // Everything at hand. How they come is tested apart.
        for part in InspectorPart::ALL {
            harness.state_mut().desk_mut().open_part(part, true);
        }
        if self.motion == Motion::Reduced {
            harness.run();
        } else {
            harness.run_steps(2);
        }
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

    /// The panel of the background, over the same diagram.
    pub fn open_background(self) -> AppHarness {
        let mut harness = self.open_sample();
        harness.get_by_label(self.language.texts().editor_background).focus();
        harness.key_press(Key::Enter);
        harness.run();
        harness
    }

    /// The work that comes back, with its notice.
    pub fn open_recovered(self) -> AppHarness {
        let files = FakeFiles::default();
        let diagram = self.open_sample().state().editor().diagram().clone();
        *files.draft.borrow_mut() = Some(WorkDraft { diagram, path: None });
        self.open_files(files)
    }

    /// One widget in the panel, and the whole diagram selected.
    pub fn open_widgets(self) -> AppHarness {
        let content = self.open_sample().state().editor().diagram().clone();
        let widgets = FakeWidgets::default();
        widgets.stored.borrow_mut().widgets.push(Widget {
            name: "Lamp circuit".into(),
            group: String::new(),
            content,
        });
        let mut harness = self.open_all(FakeSettings::default(), FakeFiles::default(), widgets);
        harness.get_by_label(self.language.texts().welcome_start).focus();
        harness.key_press(Key::Enter);
        harness.run();
        draw_sample(harness.state_mut().editor_mut());
        harness.state_mut().editor_mut().select_all();
        harness.run();
        harness
    }

    /// The menu of the theme.
    pub fn open_settings(self) -> AppHarness {
        let mut harness = self.open();
        open_menu(&mut harness, self.language.texts().settings_theme);
        harness
    }

    /// One of each part, with the one that has an action selected.
    pub fn open_circuit(self) -> AppHarness {
        let mut harness = self.open_editor();
        let button = draw_circuit(harness.state_mut().editor_mut());
        harness.state_mut().editor_mut().select([button]);
        harness.run();
        harness
    }

    /// The same circuit while it is used.
    pub fn open_test(self) -> AppHarness {
        let mut harness = self.open_circuit();
        harness.key_press(Key::F5);
        harness.run();
        assert!(harness.state().editor().player().is_some());
        harness
    }

    /// The editor of curves, for the entrance of the first shape.
    pub fn open_curve(self) -> AppHarness {
        let mut harness = self.open_selected();
        let editor = harness.state_mut().editor_mut();
        let id = editor.selection().single().unwrap();
        let entrance = Animation::new(Recipe::Pop, 0.8);
        editor.set_entrance(id, Some(entrance));
        editor.edit_curve(CurveTarget::Entrance(id), entrance.curve);
        harness.run_steps(3);
        harness
    }

    /// The panel of animations, for the entrance of the first shape.
    pub fn open_animation(self) -> AppHarness {
        let mut harness = self.open_selected();
        let editor = harness.state_mut().editor_mut();
        let id = editor.selection().single().unwrap();
        editor.set_entrance(id, Some(Animation::new(Recipe::Drop, 1.0)));
        editor.edit_animation(Some(CurveTarget::Entrance(id)), self.language.texts());
        harness.run_steps(3);
        harness
    }

    /// The blocks of the button of the circuit.
    pub fn open_blocks(self) -> AppHarness {
        let mut harness = self.open_circuit();
        harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::B);
        harness.run();
        assert!(harness.state().editor().blocks().is_open);
        harness
    }

    /// The panel of the shortcuts, from the start screen.
    pub fn open_shortcuts(self) -> AppHarness {
        let mut harness = self.open();
        harness.key_press(Key::F1);
        harness.run_steps(3);
        assert!(harness.state().settings().shortcuts().is_some());
        harness
    }

    /// The question before losing changes.
    pub fn open_question(self) -> AppHarness {
        let mut harness = self.open_sample();
        harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::N);
        harness.run();
        harness
    }

    /// With the keyboard: in a small window the button starts out of view.
    fn press(self, label: &str, screen: AppScreen) -> AppHarness {
        let mut harness = self.open();
        harness.get_by_label(label).focus();
        // The start screen of who wants motion never comes to rest.
        harness.run_steps(3);
        harness.key_press(Key::Enter);
        harness.run_steps(3);
        assert_eq!(harness.state().screen(), screen);
        // What was focused is gone: the keyboard starts again.
        harness.run();
        harness
    }
}

/// Opens a menu with the keyboard, which works in any window.
pub fn open_menu(harness: &mut AppHarness, button: &str) {
    harness.get_by_label(button).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
}
