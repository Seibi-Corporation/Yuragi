//! A circuit that is one part of another.

use egui::pos2;
use yuragi::features::editor::{
    Chip, ChipKind, DiagramFile, EditorState, Flow, ObjectId, PinId as Id, Player, Reading,
    ShapeKind, TruthTable,
};

use crate::helpers::sample_logic::{draw_adder, gate, wire, wire_from};

/// The number of the pin with this name.
fn pin(state: &EditorState, part: ObjectId, name: &str) -> u32 {
    let shape = state.diagram().shape(part).unwrap();
    shape.pins.iter().find(|pin| pin.name == name).unwrap().id
}

/// An adder as one part, alone in the diagram.
fn adder_part() -> (EditorState, ObjectId) {
    let mut state = EditorState::default();
    draw_adder(&mut state);
    state.select_all();
    assert!(state.can_make_part());
    state.make_part();
    let part = state.single_shape().unwrap().id;
    let rest: Vec<_> = state.diagram().shapes().iter().map(|shape| shape.id).collect();
    state.select(rest.into_iter().filter(|id| *id != part));
    state.delete_selection();
    (state, part)
}

#[test]
fn an_adder_is_one_part_with_its_names() {
    let (state, part) = adder_part();
    let shape = state.diagram().shape(part).unwrap();
    let pins: Vec<_> = shape.pins.iter().map(|pin| (pin.name.as_str(), pin.flow)).collect();
    let expected = [("A", Flow::In), ("Suma", Flow::Out), ("B", Flow::In), ("Acarreo", Flow::Out)];
    for pin in expected {
        assert!(pins.contains(&pin), "{pins:?}");
    }
    assert_eq!(pins.len(), 4);
}

/// Two half adders and an OR: a full one.
fn full_adder() -> EditorState {
    let (mut state, first) = adder_part();
    state.select([first]);
    state.duplicate_selection();
    let second = state.single_shape().unwrap().id;
    let or = gate(&mut state, ChipKind::Or, 900.0, 300.0);
    let inputs = [0.0, 100.0, 200.0].map(|y| state.add_shape(ShapeKind::Switch, pos2(-300.0, y)));
    let lamps = [0.0, 100.0].map(|y| state.add_shape(ShapeKind::Lamp, pos2(1200.0, y)));
    let [a, b, sum, carry] =
        ["A", "B", "Suma", "Acarreo"].map(|name| (pin(&state, first, name), name));
    let of = |state: &EditorState, (_, name): (u32, &str)| pin(state, second, name);
    let [a2, b2, sum2, carry2] = [a, b, sum, carry].map(|one| of(&state, one));
    wire(&mut state, inputs[0], first, a.0);
    wire(&mut state, inputs[1], first, b.0);
    wire_from(&mut state, first, sum.0, second, a2);
    wire(&mut state, inputs[2], second, b2);
    wire_from(&mut state, first, carry.0, or, 1);
    wire_from(&mut state, second, carry2, or, 2);
    wire(&mut state, or, lamps[1], 0);
    // The other lamp has no pins: the line goes to it by itself.
    state.select([second, lamps[0]]);
    let from = yuragi::features::editor::End { shape: second, pin: Some(sum2) };
    state.start_connector(from, pos2(0.0, 0.0));
    state.finish_gesture(pos2(1200.0, 0.0), Some(lamps[0]));
    state
}

fn is_full_adder(state: &EditorState) {
    let table = TruthTable::of(state.diagram()).unwrap();
    assert_eq!(table.rows.len(), 8);
    for (row, answers) in table.rows.iter().enumerate() {
        let sum = u64::from(row.count_ones());
        let expected = [sum & 1, sum >> 1].map(Reading::Value);
        assert_eq!(answers[..], expected, "{row:03b}");
    }
}

#[test]
fn two_parts_of_mine_make_a_larger_one() {
    is_full_adder(&full_adder());
}

#[test]
fn a_part_with_parts_inside_goes_in_the_file() {
    let mut state = full_adder();
    state.select_all();
    state.make_part();
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = |text: &str| serde_json::from_str::<DiagramFile>(text).unwrap().into_draft();
    assert_eq!(&read(&text).unwrap().diagram, state.diagram());
    // A part of a person with nothing inside.
    let own = "\"kind\":\"own\"";
    assert!(text.contains(own));
    assert!(read(&text.replacen("\"inner\":", "\"other\":", 1)).is_err());
}

#[test]
fn each_one_remembers_by_itself() {
    let mut state = EditorState::default();
    let push = gate(&mut state, ChipKind::Push, 0.0, 0.0);
    let counter =
        state.add_chip(Chip { bits: 4, ..Chip::new(ChipKind::Counter) }, pos2(200.0, 0.0));
    let probe = state.add_chip(Chip { bits: 4, ..Chip::new(ChipKind::Probe) }, pos2(400.0, 0.0));
    wire(&mut state, push, counter, Id::CLOCK);
    wire_from(&mut state, counter, Id::OUT, probe, 1);
    state.select_all();
    state.make_part();
    let first = state.single_shape().unwrap().id;
    state.duplicate_selection();
    let second = state.single_shape().unwrap().id;
    let mut ends = Vec::new();
    for part in [first, second] {
        let shape = state.diagram().shape(part).unwrap();
        let of = |flow| shape.pins.iter().find(|pin| pin.flow == flow).unwrap().id;
        let (into, out) = (of(Flow::In), of(Flow::Out));
        let push = gate(&mut state, ChipKind::Push, 0.0, 600.0);
        wire(&mut state, push, part, into);
        ends.push((push, part, out));
    }
    let mut player = Player::start(state.diagram());
    for (index, (push, ..)) in ends.iter().enumerate() {
        for _ in 0..=index {
            player.hold(*push, true);
            player.hold(*push, false);
        }
    }
    let seen = ends.iter().map(|(_, part, out)| player.reading(*part, Some(*out)).unwrap().0);
    let seen: Vec<_> = seen.collect();
    assert_eq!(seen, [1, 2].map(Reading::Value));
}

#[test]
fn what_is_inside_comes_out() {
    let (mut state, part) = adder_part();
    let inside = state.diagram().shape(part).unwrap().inner.clone().unwrap();
    state.take_out(part);
    assert_eq!(state.selection().ids().len(), inside.shapes().len());
    state.delete_selection();
    assert_eq!(state.diagram().shapes().len(), 1);
    // Figures alone are not a circuit.
    state.add_shape(ShapeKind::Rectangle, pos2(0.0, 500.0));
    state.add_shape(ShapeKind::Lamp, pos2(200.0, 500.0));
    let ids: Vec<_> = state.diagram().shapes()[1..].iter().map(|shape| shape.id).collect();
    state.select(ids);
    assert!(!state.can_make_part());
}
