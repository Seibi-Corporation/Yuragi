//! Gates, lines and clocks.

use egui::pos2;
use yuragi::features::editor::{
    Chip, ChipKind, ConnectorRoute, DiagramFile, EditorState, Flow, Logic, ObjectId, Player,
    Reading, ShapeKind, Signal, WaveForm,
};

use crate::helpers::sample_logic::{draw_adder, draw_gates, gate, wire};

fn reads(player: &Player, id: ObjectId, pin: u32) -> Reading {
    player.reading(id, Some(pin)).unwrap().0
}

fn is_on(player: &Player, id: ObjectId) -> bool {
    player.diagram().shape(id).unwrap().is_on()
}

#[test]
fn every_gate_follows_its_table() {
    // For 00, 01, 10 and 11.
    for (kind, table) in [
        (ChipKind::And, [0, 0, 0, 1]),
        (ChipKind::Nand, [1, 1, 1, 0]),
        (ChipKind::Or, [0, 1, 1, 1]),
        (ChipKind::Nor, [1, 0, 0, 0]),
        (ChipKind::Xor, [0, 1, 1, 0]),
        (ChipKind::Xnor, [1, 0, 0, 1]),
        (ChipKind::Parity, [0, 1, 1, 0]),
    ] {
        for (index, expected) in (0_u64..).zip(table) {
            let inputs = [Signal::of(index >> 1, 1), Signal::of(index & 1, 1)];
            assert_eq!(Logic::gate(kind, &inputs, 1).value(1), Some(expected), "{kind:?} {index}");
        }
    }
    for (kind, table) in [(ChipKind::Not, [1, 0]), (ChipKind::Buffer, [0, 1])] {
        for (input, expected) in (0_u64..).zip(table) {
            assert_eq!(Logic::gate(kind, &[Signal::of(input, 1)], 1).value(1), Some(expected));
        }
    }
}

#[test]
fn many_inputs_and_many_bits_at_once() {
    let inputs = [0b1100, 0b1010, 0b1111].map(|value| Signal::of(value, 4));
    let answer = |kind| Logic::gate(kind, &inputs, 4).value(4);
    assert_eq!(answer(ChipKind::And), Some(0b1000));
    assert_eq!(answer(ChipKind::Nor), Some(0));
    assert_eq!(answer(ChipKind::Xor), Some(0b1001));
    let all = [Signal::of(u64::MAX, 64); 32];
    assert_eq!(Logic::gate(ChipKind::And, &all, 64).value(64), Some(u64::MAX));
}

#[test]
fn what_is_not_known_only_matters_when_it_could_change_the_answer() {
    let unknown = Signal::unknown(1);
    let (off, on) = (Signal::bit(false), Signal::bit(true));
    assert_eq!(Logic::gate(ChipKind::And, &[off, unknown], 1).value(1), Some(0));
    assert_eq!(Logic::gate(ChipKind::Or, &[on, unknown], 1).value(1), Some(1));
    assert_eq!(Logic::gate(ChipKind::And, &[on, unknown], 1).read(1), Reading::Fight);
    assert_eq!(Logic::gate(ChipKind::Xor, &[on, Signal::LOOSE], 1).value(1), None);
}

#[test]
fn an_adder_with_switches_and_lamps() {
    let mut state = EditorState::default();
    let [a, b, sum, carry] = draw_adder(&mut state);
    let mut player = Player::start(state.diagram());
    assert_eq!([sum, carry].map(|id| is_on(&player, id)), [false, false]);
    player.press(a);
    assert_eq!([sum, carry].map(|id| is_on(&player, id)), [true, false]);
    player.press(b);
    assert_eq!([sum, carry].map(|id| is_on(&player, id)), [false, true]);
    player.press(a);
    assert_eq!([sum, carry].map(|id| is_on(&player, id)), [true, false]);
}

#[test]
fn two_gates_that_look_at_each_other_remember() {
    let mut state = EditorState::default();
    let [set, reset] = [0.0, 200.0].map(|y| gate(&mut state, ChipKind::Push, 0.0, y));
    let [q, not_q] = [0.0, 200.0].map(|y| gate(&mut state, ChipKind::Nor, 200.0, y));
    wire(&mut state, reset, q, 1);
    wire(&mut state, not_q, q, 2);
    wire(&mut state, set, not_q, 1);
    wire(&mut state, q, not_q, 2);
    let mut player = Player::start(state.diagram());
    let mut tap = |id| {
        player.hold(id, true);
        player.hold(id, false);
        [q, not_q].map(|id| reads(&player, id, Chip::OUT))
    };
    assert_eq!(tap(set), [Reading::Value(1), Reading::Value(0)]);
    assert_eq!(tap(reset), [Reading::Value(0), Reading::Value(1)]);
    assert_eq!(tap(set), [Reading::Value(1), Reading::Value(0)]);
}

#[test]
fn a_ring_that_never_rests_does_not_stop_the_window() {
    let mut state = EditorState::default();
    let push = gate(&mut state, ChipKind::Push, 0.0, 0.0);
    let nand = gate(&mut state, ChipKind::Nand, 200.0, 0.0);
    let back = gate(&mut state, ChipKind::Buffer, 400.0, 0.0);
    wire(&mut state, push, nand, 1);
    wire(&mut state, nand, back, 0);
    wire(&mut state, back, nand, 2);
    let mut player = Player::start(state.diagram());
    player.hold(push, true);
    assert_eq!(player.rests(), Some(0.0), "it goes on in the next frame");
    player.hold(push, false);
    assert_eq!(reads(&player, nand, Chip::OUT), Reading::Value(1));
    assert_eq!(player.rests(), None);
}

#[test]
fn a_line_is_let_go_shared_and_fought_over() {
    let mut state = EditorState::default();
    let [one, two] = [ChipKind::Power, ChipKind::Ground].map(|kind| {
        let y = if kind == ChipKind::Power { 0.0 } else { 300.0 };
        let source = gate(&mut state, kind, 0.0, y);
        let control = state.add_shape(ShapeKind::Switch, pos2(0.0, y + 120.0));
        let buffer = gate(&mut state, ChipKind::TriState, 200.0, y);
        wire(&mut state, source, buffer, 1);
        wire(&mut state, control, buffer, Chip::CONTROL);
        (control, buffer)
    });
    let probe = gate(&mut state, ChipKind::Probe, 400.0, 100.0);
    wire(&mut state, one.1, probe, 1);
    wire(&mut state, two.1, probe, 1);
    let mut player = Player::start(state.diagram());
    let see = |player: &Player| reads(player, probe, 1);
    assert_eq!(see(&player), Reading::Loose);
    player.press(one.0);
    assert_eq!(see(&player), Reading::Value(1));
    player.press(two.0);
    assert_eq!(see(&player), Reading::Fight);
    player.press(one.0);
    assert_eq!(see(&player), Reading::Value(0));

    // A resistor speaks only when nobody else does.
    let up = gate(&mut state, ChipKind::PullUp, 400.0, 300.0);
    wire(&mut state, up, probe, 1);
    let mut player = Player::start(state.diagram());
    assert_eq!(see(&player), Reading::Value(1));
    player.press(two.0);
    assert_eq!(see(&player), Reading::Value(0));
}

#[test]
fn a_small_number_fits_in_a_large_line() {
    let mut state = EditorState::default();
    let push = gate(&mut state, ChipKind::Push, 0.0, 0.0);
    let probe = gate(&mut state, ChipKind::Probe, 200.0, 0.0);
    state.set_chip(probe, Chip { bits: 8, ..Chip::new(ChipKind::Probe) });
    wire(&mut state, push, probe, 1);
    let mut player = Player::start(state.diagram());
    assert_eq!(reads(&player, probe, 1), Reading::Value(0));
    player.hold(push, true);
    assert_eq!(reads(&player, probe, 1), Reading::Value(1));
}

#[test]
fn a_clock_goes_with_the_time() {
    let mut state = EditorState::default();
    let clock = gate(&mut state, ChipKind::Clock, 0.0, 0.0);
    state.set_chip(clock, Chip { hertz: 2.0, ..Chip::new(ChipKind::Clock) });
    let mut player = Player::start(state.diagram());
    let mut seen = Vec::new();
    for step in 0..8 {
        player.go_on(10.0 + f64::from(step) * 0.125 + 0.01);
        seen.push(reads(&player, clock, Chip::OUT) == Reading::Value(1));
    }
    // The first look is the moment zero.
    assert_eq!(seen, [false, false, true, true, false, false, true, true]);
    assert!(player.rests().unwrap() <= 0.25);
}

#[test]
fn a_wave_goes_up_and_down_in_its_bits() {
    for (wave, heights) in [
        (WaveForm::Sine, [0.0, 0.5, 1.0, 0.5]),
        (WaveForm::Triangle, [0.0, 0.5, 1.0, 0.5]),
        (WaveForm::Saw, [0.0, 0.25, 0.5, 0.75]),
        (WaveForm::Square, [1.0, 1.0, 0.0, 0.0]),
    ] {
        for (quarter, height) in heights.into_iter().enumerate() {
            let found = wave.height(quarter as f64 / 4.0);
            assert!((found - height).abs() < 0.001, "{wave:?} {quarter}: {found}");
        }
    }
}

#[test]
fn tunnels_with_one_name_are_one_line() {
    let mut state = EditorState::default();
    let power = gate(&mut state, ChipKind::Power, 0.0, 0.0);
    let probe = gate(&mut state, ChipKind::Probe, 600.0, 0.0);
    let tunnels = [(200.0, "bus"), (400.0, "bus"), (400.0, "other")].map(|(x, name)| {
        let id = gate(&mut state, ChipKind::Tunnel, x, 0.0);
        state.start_text(id, Some(name.to_owned()));
        state.finish_text(0.0);
        id
    });
    wire(&mut state, power, tunnels[0], 1);
    wire(&mut state, tunnels[1], probe, 1);
    let player = Player::start(state.diagram());
    assert_eq!(reads(&player, probe, 1), Reading::Value(1));
    assert_eq!(reads(&player, tunnels[2], 1), Reading::Loose);
}

#[test]
fn two_lines_to_one_gate_never_look_like_one() {
    let mut state = EditorState::default();
    let [a, b, ..] = draw_adder(&mut state);
    let diagram = state.diagram();
    let turn = |from, pin| {
        let one =
            diagram.connectors().iter().find(|one| one.from == from && one.to_pin == Some(pin));
        let one = one.unwrap();
        let [from, to] = [one.from, one.to].map(|id| diagram.shape(id).unwrap());
        ConnectorRoute::of(one, (from, from.frame), (to, to.frame))[1].x
    };
    assert!((turn(a, 1) - turn(b, 2)).abs() >= 12.0);
    let up_and_down: Vec<_> = diagram
        .connectors()
        .iter()
        .filter(|one| one.to_pin.is_some())
        .map(|one| {
            let [from, to] = [one.from, one.to].map(|id| diagram.shape(id).unwrap());
            let route = ConnectorRoute::of(one, (from, from.frame), (to, to.frame));
            (one.from, route[1].x)
        })
        .collect();
    for (one, x) in &up_and_down {
        let others = up_and_down.iter().filter(|(other, _)| other != one);
        assert!(others.into_iter().all(|(_, other)| (x - other).abs() >= 12.0));
    }
}

#[test]
fn a_connector_finds_a_free_input_by_itself() {
    let mut state = EditorState::default();
    let sources = [0.0, 100.0, 200.0].map(|y| gate(&mut state, ChipKind::Push, 0.0, y));
    let and = gate(&mut state, ChipKind::And, 200.0, 100.0);
    for source in &sources[..2] {
        state.select([*source, and]);
        state.connect_selection();
    }
    let pins: Vec<_> = state.diagram().connectors().iter().map(|one| one.to_pin).collect();
    assert_eq!(pins, [Some(1), Some(2)]);
    assert_eq!(state.end_on(and, Flow::Out).pin, Some(Chip::OUT));
}

#[test]
fn fewer_inputs_take_their_lines_with_them() {
    let mut state = EditorState::default();
    let push = gate(&mut state, ChipKind::Push, 0.0, 0.0);
    let or = gate(&mut state, ChipKind::Or, 200.0, 0.0);
    state.set_chip(or, Chip { inputs: 8, ..Chip::new(ChipKind::Or) });
    let tall = state.diagram().shape(or).unwrap().frame.height();
    wire(&mut state, push, or, 2);
    wire(&mut state, push, or, 7);
    state.close_step();
    state.set_chip(or, Chip { inputs: 4, ..Chip::new(ChipKind::Or) });
    assert_eq!(state.diagram().connectors().len(), 1);
    assert!(state.diagram().shape(or).unwrap().frame.height() < tall);
    state.undo();
    assert_eq!(state.diagram().connectors().len(), 2);
}

#[test]
fn a_circuit_goes_in_the_file() {
    let mut state = EditorState::default();
    draw_gates(&mut state);
    draw_adder(&mut state);
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = |text: &str| {
        serde_json::from_str::<DiagramFile>(text).unwrap().into_draft().map(|draft| draft.diagram)
    };
    assert_eq!(&read(&text).unwrap(), state.diagram());
    assert!(read(&text.replacen("\"bits\":1", "\"bits\":90", 1)).is_err());
    assert!(read(&text.replacen("\"inputs\":2", "\"inputs\":0", 1)).is_err());
}
