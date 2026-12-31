//! Transistors, resistors and the rest, and lines that keep apart.

use egui::pos2;
use yuragi::features::editor::{
    Chip, ChipKind, EditorState, Lanes, ObjectId, PinId as Id, Player, Reading, ShapeKind,
    TruthTable,
};

use crate::helpers::sample_logic::{draw_adder, gate, wire, wire_from};

/// A switch in each input, a probe, and what goes between them.
struct Table {
    state: EditorState,
    inputs: Vec<ObjectId>,
    probe: ObjectId,
}

impl Table {
    fn new(inputs: u8) -> Self {
        let mut state = EditorState::default();
        let inputs = (0..inputs).map(|index| {
            state.add_shape(ShapeKind::Switch, pos2(-400.0, f32::from(index) * 100.0))
        });
        let inputs = inputs.collect();
        let probe = gate(&mut state, ChipKind::Probe, 900.0, 0.0);
        Self { state, inputs, probe }
    }

    fn add(&mut self, kind: ChipKind, x: f32) -> ObjectId {
        gate(&mut self.state, kind, x, 400.0)
    }

    fn join(&mut self, from: (ObjectId, u32), to: (ObjectId, u32)) {
        wire_from(&mut self.state, from.0, from.1, to.0, to.1);
    }

    fn input(&mut self, index: usize, to: (ObjectId, u32)) {
        let from = self.inputs[index];
        wire(&mut self.state, from, to.0, to.1);
    }

    fn answers(&self) -> Vec<Reading> {
        let table = TruthTable::of(self.state.diagram()).unwrap();
        assert_eq!(table.outputs, [self.probe]);
        table.rows.into_iter().map(|row| row[0]).collect()
    }
}

const ON: Reading = Reading::Value(1);
const OFF: Reading = Reading::Value(0);

#[test]
fn four_transistors_make_a_nand() {
    let mut table = Table::new(2);
    let probe = (table.probe, Id::FIRST);
    let [up, down] = [ChipKind::Power, ChipKind::Ground].map(|kind| table.add(kind, 0.0));
    // Two that go up side by side, and two that go down in a row.
    for index in 0..2 {
        let above = table.add(ChipKind::Pmos, 200.0);
        table.input(index, (above, Id::FIRST));
        table.join((up, Id::OUT), (above, Id::SECOND));
        table.join((above, Id::OUT), probe);
    }
    let [near, far] = [500.0, 600.0].map(|x| table.add(ChipKind::Nmos, x));
    table.input(0, (near, Id::FIRST));
    table.input(1, (far, Id::FIRST));
    table.join((down, Id::OUT), (far, Id::SECOND));
    table.join((far, Id::OUT), (near, Id::SECOND));
    table.join((near, Id::OUT), probe);
    assert_eq!(table.answers(), [ON, ON, ON, OFF]);
}

#[test]
fn a_resistor_speaks_only_when_nobody_else_does() {
    let mut table = Table::new(1);
    let probe = (table.probe, Id::FIRST);
    let [up, down] = [ChipKind::Power, ChipKind::Ground].map(|kind| table.add(kind, 0.0));
    let resistor = table.add(ChipKind::Resistor, 200.0);
    let transistor = table.add(ChipKind::Nmos, 400.0);
    table.join((up, Id::OUT), (resistor, Id::FIRST));
    table.join((resistor, Id::OUT), probe);
    table.input(0, (transistor, Id::FIRST));
    table.join((down, Id::OUT), (transistor, Id::SECOND));
    table.join((transistor, Id::OUT), probe);
    assert_eq!(table.answers(), [ON, OFF], "it turns the signal around");
}

#[test]
fn diodes_put_lines_together() {
    let mut table = Table::new(2);
    let probe = (table.probe, Id::FIRST);
    for index in 0..2 {
        let diode = table.add(ChipKind::Diode, 200.0);
        table.input(index, (diode, Id::FIRST));
        table.join((diode, Id::OUT), probe);
    }
    let down = table.add(ChipKind::PullDown, 400.0);
    table.join((down, Id::OUT), probe);
    assert_eq!(table.answers(), [OFF, ON, ON, ON]);
}

#[test]
fn a_relay_and_a_gate_choose_a_way() {
    for (kind, control, expected) in [
        (ChipKind::Relay, Id::CONTROL, [Reading::Loose, ON]),
        (ChipKind::Transmission, Id::CONTROL, [Reading::Loose, ON]),
    ] {
        let mut table = Table::new(1);
        let battery = table.add(ChipKind::Battery, 0.0);
        let coil = table.add(ChipKind::Inductor, 100.0);
        let part = table.add(kind, 300.0);
        table.join((battery, Id::OUT), (coil, Id::FIRST));
        table.join((coil, Id::OUT), (part, Id::FIRST));
        table.input(0, (part, control));
        let probe = (table.probe, Id::FIRST);
        table.join((part, Id::OUT), probe);
        assert_eq!(table.answers(), expected, "{kind:?}");
    }
}

#[test]
fn a_block_is_only_a_drawing() {
    let chip = Chip { inputs: 3, choice: 4, ..Chip::new(ChipKind::Block) };
    assert_eq!(chip.pins().len(), 7);
    let mut state = EditorState::default();
    let block = state.add_chip(chip, pos2(0.0, 0.0));
    let probe = gate(&mut state, ChipKind::Probe, 300.0, 0.0);
    wire(&mut state, block, probe, 1);
    let player = Player::start(state.diagram());
    assert_eq!(player.reading(probe, Some(1)).unwrap().0, Reading::Loose);
}

#[test]
fn lines_that_say_different_things_keep_apart() {
    let mut state = EditorState::default();
    draw_adder(&mut state);
    // One more pair whose lines would turn in the same place.
    for (from, to) in [((60.0, 400.0), (430.0, 600.0)), ((60.0, 600.0), (430.0, 400.0))] {
        let from = gate(&mut state, ChipKind::Push, from.0, from.1);
        let to = gate(&mut state, ChipKind::Probe, to.0, to.1);
        wire(&mut state, from, to, 1);
    }
    let diagram = state.diagram();
    let lanes = Lanes::of(diagram, |shape| shape.frame);
    let mut turns = Vec::new();
    for one in diagram.connectors() {
        let [from, to] = [one.from, one.to].map(|id| diagram.shape(id).unwrap());
        let route = lanes.route(one, (from, from.frame), (to, to.frame));
        if let [_, a, b, _] = route[..] {
            turns.push(((one.from, one.from_pin), a.x, a.y.min(b.y), a.y.max(b.y)));
        }
    }
    assert!(turns.len() >= 5);
    for (index, one) in turns.iter().enumerate() {
        for other in &turns[..index] {
            let is_over = one.2 < other.3 && other.2 < one.3 && (one.1 - other.1).abs() < 7.9;
            assert!(one.0 == other.0 || !is_over, "{one:?} {other:?}");
        }
    }
}
