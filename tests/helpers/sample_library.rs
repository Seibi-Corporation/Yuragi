use egui::{Key, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Animation, Diagram, EditorState, Library, Recipe, ShapeKind, Side, Widget,
};

use super::fake_files::FakeFiles;
use super::fake_settings::FakeSettings;
use super::fake_widgets::FakeWidgets;
use super::sample_circuit::draw_circuit;
use super::sample_diagram::draw_sample;
use super::sample_picture::{sample_picture, wait_pictures};
use super::{AppHarness, Scene};

fn drawn(draw: impl FnOnce(&mut EditorState)) -> Diagram {
    let mut state = EditorState::default();
    draw(&mut state);
    state.diagram().clone()
}

/// Three steps that come in one after another.
fn steps(state: &mut EditorState) {
    let mut last = state.add_shape(ShapeKind::Rounded, pos2(100.0, 100.0));
    let texts = ["Idea", "Plan", "Listo"];
    let swatches = [YuragiSwatch::Amber, YuragiSwatch::Blue, YuragiSwatch::Green];
    for (index, (text, swatch)) in texts.into_iter().zip(swatches).enumerate() {
        if index > 0 {
            last = state.add_neighbor(last, Side::Right).unwrap();
        }
        state.set_swatch(swatch);
        state.start_text(last, Some(text.to_owned()));
        state.finish_text(0.0);
        let entrance = Animation::new(Recipe::Pop, 0.6 + 0.3 * index as f32);
        state.set_entrance(last, Some(entrance));
    }
}

/// Six widgets in two groups, with every kind of thing inside.
pub fn sample_library() -> Library {
    let widget = |name: &str, group: &str, content| Widget {
        name: name.to_owned(),
        group: group.to_owned(),
        content,
    };
    let circuit = drawn(|state| {
        draw_circuit(state);
    });
    let photo = drawn(|state| {
        let id = state.add_picture(sample_picture(), pos2(0.0, 0.0));
        state.set_cut(id, ShapeKind::Ellipse);
    });
    let lamp = drawn(|state| {
        let ids = [ShapeKind::Switch, ShapeKind::Lamp].map(|kind| {
            let x = if kind == ShapeKind::Lamp { 220.0 } else { 40.0 };
            state.add_shape(kind, pos2(x, 60.0))
        });
        state.set_swatch(YuragiSwatch::Amber);
        state.select(ids);
        state.connect_selection();
    });
    let store = drawn(|state| {
        state.add_shape(ShapeKind::Cylinder, pos2(100.0, 100.0));
        state.set_swatch(YuragiSwatch::Crimson);
    });
    let sample = drawn(|state| {
        draw_sample(state);
    });
    let widgets = vec![
        widget("Tablero", "Circuitos", circuit),
        widget("Foco con interruptor", "Circuitos", lamp),
        widget("Tres pasos", "Procesos", drawn(steps)),
        widget("Decisión", "Procesos", sample),
        widget("Atardecer", "", photo),
        widget("Base de datos", "", store),
    ];
    Library { widgets, ..Library::default() }
}

impl Scene {
    pub fn open_library(self) -> AppHarness {
        self.open_library_with(FakeFiles::default(), sample_library()).0
    }

    pub fn open_empty_library(self) -> AppHarness {
        self.open_library_with(FakeFiles::default(), Library::default()).0
    }

    pub fn open_library_with(
        self,
        files: FakeFiles,
        library: Library,
    ) -> (AppHarness, FakeWidgets) {
        let widgets = FakeWidgets::default();
        *widgets.stored.borrow_mut() = library;
        let mut harness = self.open_all(FakeSettings::default(), files, widgets.clone());
        harness.get_by_label(self.language.texts().library_title).focus();
        harness.run_steps(3);
        harness.key_press(Key::Enter);
        harness.run_steps(3);
        assert_eq!(harness.state().screen(), yuragi::app::AppScreen::Library);
        wait_pictures(&mut harness);
        (harness, widgets)
    }

    /// The first widget, ready to be drawn again.
    pub fn open_workshop(self) -> AppHarness {
        let mut harness = self.open_detail();
        harness.get_by_label(self.language.texts().library_edit).focus();
        harness.run_steps(3);
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(harness.state().screen(), yuragi::app::AppScreen::Workshop);
        harness
    }

    /// The card of the first widget, which works.
    pub fn open_detail(self) -> AppHarness {
        let mut harness = self.open_library();
        open_card(&mut harness, "Tablero");
        harness
    }
}

/// Opens a widget with the keyboard.
pub fn open_card(harness: &mut AppHarness, name: &str) {
    harness.get_by(|node| node.label().is_some_and(|label| label.starts_with(name))).focus();
    harness.run_steps(3);
    harness.key_press(Key::Enter);
    harness.run_steps(3);
}
