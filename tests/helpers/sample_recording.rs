use std::time::Duration;

use egui::ViewportCommand;
use yuragi::core::platform::Chosen;
use yuragi::features::editor::RecordDesk;

use super::fake_files::FakeFiles;
use super::fake_sound::FakeSound;
use super::{AppHarness, Scene};

/// Gives the app the photos of the window that it asks for, as a computer does.
pub fn take_photos(harness: &mut AppHarness) {
    let output = harness.output().viewport_output.clone();
    let commands = output.into_values().flat_map(|one| one.commands);
    for command in commands {
        if let ViewportCommand::Screenshot(photo) = command {
            let image = harness.render().unwrap();
            let size = [image.width() as usize, image.height() as usize];
            let image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
            photo.complete(std::sync::Arc::new(image));
        }
    }
}

/// The app is used for a while, in real time.
pub fn go_on(harness: &mut AppHarness, steps: usize) {
    for _ in 0..steps {
        harness.step();
        take_photos(harness);
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// An app with a microphone, where the next file is this one.
pub fn recording(scene: Scene, sound: &FakeSound, path: &std::path::Path) -> AppHarness {
    let files = FakeFiles::default();
    files.will_choose(Chosen::File(path.to_owned()));
    let mut harness = scene.open_files_in_editor(files);
    *harness.state_mut().recording_mut() = RecordDesk::new(Box::new(sound.clone()));
    harness
}

impl Scene {
    fn open_files_in_editor(self, files: FakeFiles) -> AppHarness {
        use egui_kittest::kittest::Queryable as _;
        let texts = self.language.texts();
        let mut harness = self.open_files(files);
        // With the keys, so the pointer is over nothing.
        harness.get_by_label(texts.welcome_start).focus();
        harness.key_press(egui::Key::Enter);
        harness.run();
        harness
    }

    /// A recording that rests, over the canvas or over the library.
    fn open_resting(self, is_library: bool) -> AppHarness {
        let sound = FakeSound::default();
        let path = std::env::temp_dir().join("yuragi_resting.mp4");
        let mut harness = recording(self, &sound, &path);
        let ctx = harness.ctx.clone();
        harness.state_mut().recording_mut().begin_soon(&ctx, path);
        if is_library {
            harness.key_press_modifiers(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::L,
            );
        }
        harness.run_steps(95);
        harness.state_mut().recording_mut().turn();
        harness.run();
        harness
    }

    pub fn open_record_strip(self) -> AppHarness {
        self.open_resting(false)
    }

    pub fn open_record_float(self) -> AppHarness {
        self.open_resting(true)
    }

    /// The window that asks how to record.
    pub fn open_record(self) -> AppHarness {
        let sound = FakeSound::default();
        let mut harness = recording(self, &sound, std::path::Path::new("nowhere.mp4"));
        harness.state_mut().editor_mut().asks_to_record = true;
        harness.run();
        harness
    }
}
