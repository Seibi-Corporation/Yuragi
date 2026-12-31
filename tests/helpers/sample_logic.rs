use egui::pos2;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{Chip, ChipKind, EditorState, End, Flow, ObjectId, ShapeKind};

use super::{AppHarness, Scene};

/// Joins the output of one part to an input of another, by the order of the
/// inputs. Zero is the first one that has nothing.
pub fn wire(state: &mut EditorState, from: ObjectId, to: ObjectId, input: u32) {
    let start = state.end_on(from, Flow::Out);
    let end =
        if input == 0 { state.end_on(to, Flow::In) } else { End { shape: to, pin: Some(input) } };
    let place = |state: &EditorState, end: End| {
        let shape = state.diagram().shape(end.shape).unwrap();
        shape.pin(end.pin).map_or(shape.frame.center(), |pin| pin.place(shape.frame))
    };
    let (first, last) = (place(state, start), place(state, end));
    state.start_connector(start, first);
    state.finish_gesture(last, Some(to));
}

pub fn gate(state: &mut EditorState, kind: ChipKind, x: f32, y: f32) -> ObjectId {
    state.add_chip(Chip::new(kind), pos2(x, y))
}

fn named(state: &mut EditorState, id: ObjectId, name: &str) -> ObjectId {
    state.start_text(id, Some(name.to_owned()));
    state.finish_text(0.0);
    id
}

/// Two switches that add: the sum with a XOR and what is carried with an AND.
pub fn draw_adder(state: &mut EditorState) -> [ObjectId; 4] {
    let switch = |state: &mut EditorState, y, name| {
        let id = state.add_shape(ShapeKind::Switch, pos2(60.0, y));
        named(state, id, name)
    };
    let (a, b) = (switch(state, 60.0, "A"), switch(state, 180.0, "B"));
    let xor = gate(state, ChipKind::Xor, 260.0, 72.0);
    let and = gate(state, ChipKind::And, 260.0, 200.0);
    let lamp = |state: &mut EditorState, y, name| {
        let id = state.add_shape(ShapeKind::Lamp, pos2(430.0, y));
        state.set_swatch(YuragiSwatch::Amber);
        named(state, id, name)
    };
    let (sum, carry) = (lamp(state, 72.0, "Suma"), lamp(state, 200.0, "Acarreo"));
    for (index, from) in [(1, a), (2, b)] {
        wire(state, from, xor, index);
        wire(state, from, and, index);
    }
    wire(state, xor, sum, 0);
    wire(state, and, carry, 0);
    state.select([]);
    [a, b, sum, carry]
}

/// Every gate, as the books draw it.
pub fn draw_gates(state: &mut EditorState) {
    let kinds = ChipKind::GATES.into_iter().chain(ChipKind::SOURCES).chain(ChipKind::LINES);
    let (mut x, mut y) = (70.0, 50.0);
    for kind in kinds {
        gate(state, kind, x, y);
        x += 130.0;
        if x > 640.0 {
            (x, y) = (70.0, y + 90.0);
        }
    }
    state.select([]);
}

impl Scene {
    /// The adder while it is used, with both switches on.
    pub fn open_logic(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let [a, b, ..] = draw_adder(editor);
        editor.fit_all();
        harness.run();
        harness.key_press(egui::Key::F5);
        harness.run();
        let player = harness.state_mut().editor_mut().player_mut().unwrap();
        player.press(a);
        player.press(b);
        harness.run();
        harness
    }

    /// The panel of the parts, all of them drawn, and an OR selected.
    pub fn open_gates(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_gates(editor);
        editor.panel = yuragi::features::editor::PanelGroup::Logic;
        let or = editor.diagram().shapes()[1].id;
        editor.select([or]);
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }
}
