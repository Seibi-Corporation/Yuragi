//! A process of a shop, in three lanes.

use egui::{Pos2, pos2};
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{EditorState, NewObject, ObjectId, ShapeKind};

use super::{AppHarness, Scene};

const STEPS: [(usize, f32, ShapeKind, &str); 5] = [
    (0, 220.0, ShapeKind::Rounded, "Hace el pedido"),
    (1, 220.0, ShapeKind::Rectangle, "Cobra"),
    (1, 440.0, ShapeKind::Diamond, "¿Hay?"),
    (2, 440.0, ShapeKind::Rectangle, "Empaca"),
    (0, 640.0, ShapeKind::Rounded, "Recibe"),
];

/// Gives the lanes and the steps.
pub fn draw_lanes(state: &mut EditorState) -> ([ObjectId; 3], Vec<ObjectId>) {
    state.add_new(&NewObject::Filled(ShapeKind::Lane, "Cliente"), Pos2::ZERO);
    let first = state.single_lane().unwrap();
    let second = state.add_lane(first, false).unwrap();
    let third = state.add_lane(second, false).unwrap();
    let lanes = [first, second, third];
    let names = [
        ("Cliente", YuragiSwatch::Blue),
        ("Caja", YuragiSwatch::Amber),
        ("Almacén", YuragiSwatch::Green),
    ];
    for (id, (name, swatch)) in lanes.into_iter().zip(names) {
        state.select([id]);
        state.set_swatch(swatch);
        state.start_text(id, Some(name.to_owned()));
        state.finish_text(0.0);
    }
    let steps = STEPS.map(|(lane, x, kind, words)| {
        let frame = state.diagram().shape(lanes[lane]).unwrap().frame;
        let id = state.add_shape(kind, pos2(frame.left() + x, frame.center().y));
        state.start_text(id, Some(words.to_owned()));
        state.finish_text(0.0);
        id
    });
    for pair in steps.windows(2) {
        state.select(pair.iter().copied());
        state.connect_selection();
    }
    state.select([]);
    (lanes, steps.to_vec())
}

impl Scene {
    pub fn open_lanes(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_lanes(editor);
        editor.fit_all();
        harness.run();
        harness
    }

    pub fn open_lane(self) -> AppHarness {
        let mut harness = self.open_lanes();
        let editor = harness.state_mut().editor_mut();
        let id = editor.diagram().shapes().iter().find(|one| one.text == "Caja").unwrap().id;
        editor.select([id]);
        harness.run();
        harness
    }
}
