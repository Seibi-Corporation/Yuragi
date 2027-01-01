//! A document with several pages.

use egui::Key;
use egui_kittest::kittest::Queryable as _;

use super::{AppHarness, Scene};

impl Scene {
    /// Three pages, and the first one in use.
    pub fn open_pages(self) -> AppHarness {
        let mut harness = self.open_sample();
        let editor = harness.state_mut().editor_mut();
        editor.name_page(0, "Lamp");
        editor.copy_page(0, "Lamp at night".to_owned());
        editor.add_page();
        editor.turn_to(0);
        harness.run();
        harness
    }

    /// The same, with its menu.
    pub fn open_pages_menu(self) -> AppHarness {
        let mut harness = self.open_pages();
        let texts = self.language.texts();
        harness.get_by_label(&texts.pages_title_now("Lamp", "3")).focus();
        harness.key_press(Key::Enter);
        harness.run();
        harness
    }
}
