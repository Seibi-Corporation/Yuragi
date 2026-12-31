use egui::pos2;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Chip, ChipKind, EditorState, End, Flow, ObjectId, PanelGroup, PinId, Shape, ShapeKind,
};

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

/// A clock that counts, a memory that says what to light, and the lamps.
pub fn draw_lights(state: &mut EditorState) -> [ObjectId; 3] {
    let add = |state: &mut EditorState, chip, x, y| state.add_chip(chip, pos2(x, y));
    let clock = add(state, Chip { hertz: 3.0, ..Chip::new(ChipKind::Clock) }, 60.0, 120.0);
    let counter = add(state, Chip { bits: 3, ..Chip::new(ChipKind::Counter) }, 220.0, 60.0);
    let rom = Chip { bits: 6, choice: 3, ..Chip::new(ChipKind::Rom) };
    let rom = add(state, rom, 440.0, 60.0);
    state.set_cells(rom, vec![0b100_001, 0b010_010, 0b001_100, 0b010_010, 0b111_111, 0, 0b101_010]);
    let bus = Chip { inputs: 6, bits: 6, ..Chip::new(ChipKind::Splitter) };
    let bus = add(state, bus, 600.0, 60.0);
    wire(state, clock, counter, PinId::CLOCK);
    wire(state, counter, rom, PinId::ADDRESS);
    wire(state, rom, bus, 1);
    for index in 0..6_u8 {
        let y = f32::from(index) * 72.0 - 100.0;
        let lamp = state.add_shape(ShapeKind::Lamp, pos2(780.0, y));
        state.set_swatch(YuragiSwatch::Amber);
        wire(state, bus, lamp, 0);
    }
    state.select([]);
    [clock, counter, rom]
}

/// The parts of these groups, in rows.
pub fn draw_parts(state: &mut EditorState, kinds: impl IntoIterator<Item = ChipKind>) {
    let (mut x, mut y, mut tallest) = (0.0, 0.0, 0.0_f32);
    for kind in kinds {
        let size = Chip::new(kind).size();
        if x + size.x > 1000.0 {
            (x, y, tallest) = (0.0, y + tallest + 32.0, 0.0);
        }
        gate(state, kind, x + size.x / 2.0, y + size.y / 2.0);
        x += size.x + 40.0;
        tallest = tallest.max(size.y);
    }
    state.select([]);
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
        self.open_parts(PanelGroup::Logic, ChipKind::Or, draw_gates)
    }

    pub fn open_sums(self) -> AppHarness {
        self.open_parts(PanelGroup::Sums, ChipKind::Alu, |state| {
            draw_parts(state, ChipKind::CHOOSERS.into_iter().chain(ChipKind::ARITHMETIC));
        })
    }

    pub fn open_memory(self) -> AppHarness {
        self.open_parts(PanelGroup::Memory, ChipKind::Ram, |state| {
            draw_parts(state, ChipKind::FLIPS.into_iter().chain(ChipKind::MEMORY));
        })
    }

    fn open_parts(
        self,
        panel: PanelGroup,
        kind: ChipKind,
        draw: impl FnOnce(&mut EditorState),
    ) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw(editor);
        editor.panel = panel;
        let is_it = |shape: &Shape| shape.chip.is_some_and(|chip| chip.kind == kind);
        let one = editor.diagram().shapes().iter().find(|shape| is_it(shape)).unwrap().id;
        editor.select([one]);
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }

    /// Lamps that a memory lights, in the fifth step.
    pub fn open_lights(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let [clock, ..] = draw_lights(editor);
        // Every picture has to be the same: a button instead of the time.
        editor.set_chip(clock, Chip::new(ChipKind::Push));
        editor.fit_all();
        harness.run();
        harness.key_press(egui::Key::F5);
        harness.run();
        let player = harness.state_mut().editor_mut().player_mut().unwrap();
        for _ in 0..4 {
            player.hold(clock, true);
            player.hold(clock, false);
        }
        harness.run();
        harness
    }
}
