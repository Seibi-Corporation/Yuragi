//! A document with several pages.

use egui::Key;
use egui_kittest::kittest::Queryable as _;

use yuragi::features::editor::{ExportKind, ExportPart, PageWay};

use super::{AppHarness, Scene};

impl Scene {
    /// Three pages, and the first one in use.
    pub fn open_pages(self) -> AppHarness {
        let mut harness = self.open_sample();
        let editor = harness.state_mut().editor_mut();
        editor.name_page(0, "Kitchen");
        editor.copy_page(0, "Kitchen at night".to_owned());
        editor.add_page();
        editor.turn_to(0);
        harness.run();
        harness
    }

    /// The same, with its menu.
    pub fn open_pages_menu(self) -> AppHarness {
        let mut harness = self.open_pages();
        let texts = self.language.texts();
        harness.get_by_label(&texts.pages_title_now("Kitchen", "3")).focus();
        harness.key_press(Key::Enter);
        harness.run();
        harness
    }
}

impl Scene {
    /// Three layers: one hidden and one locked, with something of each selected.
    pub fn open_layers(self) -> AppHarness {
        let mut harness = self.open_sample();
        let editor = harness.state_mut().editor_mut();
        let ids: Vec<_> = editor.diagram().shapes().iter().map(|shape| shape.id).collect();
        for (name, id) in [("Notes", ids[2]), ("Result", ids[3])] {
            editor.add_layer();
            let layer = editor.layer();
            editor.change_layer(layer, |layer| layer.name = name.to_owned());
            editor.select([id]);
            editor.take_to_layer(layer);
        }
        let layers = editor.diagram().layers();
        editor.change_layer(layers[1].id, |layer| layer.is_hidden = true);
        editor.change_layer(layers[2].id, |layer| layer.is_locked = true);
        editor.use_layer(0);
        editor.select([ids[0]]);
        editor.turn_lock();
        editor.shows_layers = true;
        harness.run();
        harness
    }
}

impl Scene {
    /// Everything selected, to put it in line.
    pub fn open_order(self) -> AppHarness {
        let mut harness = self.open_sample();
        harness.state_mut().editor_mut().select_all();
        harness.run();
        harness
    }

    /// The bar that looks for words, with something found.
    pub fn open_seeking(self) -> AppHarness {
        let mut harness = self.open_sample();
        let editor = harness.state_mut().editor_mut();
        editor.start_seeking();
        let seeker = editor.seeker_mut().unwrap();
        (seeker.words, seeker.with) = ("lamp".to_owned(), "Light".to_owned());
        editor.seek_next(false);
        harness.run();
        harness
    }
}

impl Scene {
    /// The window that exports: every page of a document, in a PDF.
    pub fn open_export(self) -> AppHarness {
        let mut harness = self.open_pages();
        let editor = harness.state_mut().editor_mut();
        let id = editor.diagram().shapes()[0].id;
        editor.select([id]);
        editor.open_export();
        editor.exporting.kind = ExportKind::Pdf;
        editor.exporting.part = ExportPart::Book;
        harness.run();
        harness
    }

    /// The one of an image without its background.
    pub fn open_export_image(self) -> AppHarness {
        let mut harness = self.open_sample();
        let editor = harness.state_mut().editor_mut();
        editor.open_export();
        editor.exporting.is_clear = true;
        harness.run();
        harness
    }
}

impl Scene {
    /// A figure that takes to another page.
    pub fn open_link(self) -> AppHarness {
        let mut harness = self.open_pages();
        let editor = harness.state_mut().editor_mut();
        let id = editor.diagram().shapes()[0].id;
        editor.select([id]);
        editor.set_link(id, Some(PageWay::Next));
        harness.run();
        harness
    }
}

impl Scene {
    /// The finder, with the answers of some words.
    pub fn open_finder(self) -> AppHarness {
        let mut harness = self.open_pages();
        let editor = harness.state_mut().editor_mut();
        editor.open_finder();
        editor.finder_mut().unwrap().words = "sql".to_owned();
        harness.run();
        harness
    }

    /// The menu of the right button, over a figure.
    pub fn open_context_menu(self) -> AppHarness {
        let mut harness = self.open_selected();
        harness.key_press_modifiers(egui::Modifiers::SHIFT, Key::F10);
        harness.run();
        harness
    }
}

impl Scene {
    /// A figure, with the sections of its panel as they come.
    pub fn open_folded(self) -> AppHarness {
        let mut harness = self.open_selected();
        harness.state_mut().desk_mut().reset();
        harness.run();
        harness
    }
}

impl Scene {
    /// The first screen, with the last diagrams.
    pub fn open_recents(self) -> AppHarness {
        let sample = self.open_sample().state().editor().diagram().clone();
        let files = super::fake_files::FakeFiles::default();
        for name in ["home/Kitchen.yuragi", "work/Orders.yuragi"] {
            files.files.borrow_mut().insert(name.into(), sample.clone());
            files.recents.borrow_mut().push(name.into());
        }
        self.open_files(files)
    }
}
