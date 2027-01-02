//! The time of a circuit, how its lines went, and its truth table.

use egui::{Key, pos2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Chip, ChipKind, EditorState, ObjectId, PinId as Id, Player, Reading, ShapeKind, TruthTable,
};

use crate::helpers::sample_logic::{draw_adder, draw_lights, gate, wire, wire_from};
use crate::helpers::{AppHarness, Scene};

/// A clock that goes this fast, and what counts it.
fn counted(hertz: f32) -> (EditorState, ObjectId, ObjectId) {
    let mut state = EditorState::default();
    let clock = state.add_chip(Chip { hertz, ..Chip::new(ChipKind::Clock) }, pos2(0.0, 0.0));
    let counter = gate(&mut state, ChipKind::Counter, 300.0, 0.0);
    wire(&mut state, clock, counter, Id::CLOCK);
    (state, clock, counter)
}

fn count(player: &Player, counter: ObjectId) -> Reading {
    player.reading(counter, Some(Id::OUT)).unwrap().0
}

#[test]
fn no_beat_is_lost_between_two_frames() {
    let (state, _, counter) = counted(1000.0);
    let mut player = Player::start(state.diagram());
    player.go_on(5.0);
    player.go_on(5.1);
    assert_eq!(count(&player, counter), Reading::Value(100));
    player.go_on(5.2);
    assert_eq!(count(&player, counter), Reading::Value(200));
}

#[test]
fn the_time_rests_and_goes_slowly() {
    let (state, _, counter) = counted(10.0);
    let mut player = Player::start(state.diagram());
    player.go_on(0.0);
    player.pause(true);
    player.go_on(3.0);
    assert_eq!((count(&player, counter), player.rests()), (Reading::Value(0), None));
    player.pause(false);
    player.set_pace(0.5);
    // What it rested does not come back.
    player.go_on(4.01);
    assert_eq!(count(&player, counter), Reading::Value(5));
    assert!(player.rests().unwrap() <= 0.1);
}

#[test]
fn one_beat_at_a_time() {
    let (state, clock, counter) = counted(2.0);
    let mut player = Player::start(state.diagram());
    let mut seen = Vec::new();
    for _ in 0..4 {
        player.step();
        // The frames go on, and nothing moves.
        player.go_on(9.0);
        seen.push((player.reading(clock, Some(Id::OUT)).unwrap().0, count(&player, counter)));
    }
    let [off, on, two] = [0, 1, 2].map(Reading::Value);
    assert_eq!(seen, [(on, on), (off, on), (on, two), (off, two)]);
}

#[test]
fn each_line_leaves_its_way() {
    let mut state = EditorState::default();
    let [clock, counter, _] = draw_lights(&mut state);
    let probe = state.add_chip(Chip { bits: 3, ..Chip::new(ChipKind::Probe) }, pos2(0.0, -300.0));
    wire_from(&mut state, counter, Id::OUT, probe, Id::FIRST);
    let mut player = Player::start(state.diagram());
    for _ in 0..5 {
        player.step();
    }
    let traces = player.traces();
    assert_eq!(traces.all[0].id, clock, "the clock goes first");
    let trace = traces.all.iter().find(|trace| trace.id == probe).unwrap();
    let values: Vec<_> = trace.changes.iter().map(|(_, reading)| *reading).collect();
    assert_eq!(values, [0, 1, 2, 3].map(Reading::Value));
    // Three times a second: it goes up in the half of each beat.
    let times: Vec<_> = trace.changes.iter().map(|(time, _)| *time).collect();
    for (time, expected) in times.into_iter().zip([0.0, 1.0 / 6.0, 0.5, 5.0 / 6.0]) {
        assert!((time - expected).abs() < 0.001, "{time} {expected}");
    }
}

#[test]
fn the_table_of_an_adder() {
    let mut state = EditorState::default();
    let [a, b, sum, carry] = draw_adder(&mut state);
    let table = TruthTable::of(state.diagram()).unwrap();
    assert_eq!((&table.inputs, &table.outputs), (&vec![a, b], &vec![sum, carry]));
    assert!(!table.remembers);
    let rows: Vec<_> = table.rows.iter().map(|row| [row[0], row[1]]).collect();
    let [off, on] = [0, 1].map(Reading::Value);
    assert_eq!(rows, [[off, off], [on, off], [on, off], [off, on]]);

    // A row goes to the diagram.
    let mut player = Player::start(state.diagram());
    player.put(&table, 1);
    let is_on = |player: &Player, id| player.diagram().shape(id).unwrap().is_on();
    assert_eq!([a, b, sum, carry].map(|id| is_on(&player, id)), [false, true, true, false]);
    player.put(&table, 3);
    assert_eq!([a, b, sum, carry].map(|id| is_on(&player, id)), [true, true, false, true]);
}

#[test]
fn a_table_that_does_not_fit_says_so() {
    let mut state = EditorState::default();
    let or = state.add_chip(Chip { inputs: 9, ..Chip::new(ChipKind::Or) }, pos2(400.0, 0.0));
    for index in 0..9_u8 {
        let switch = state.add_shape(ShapeKind::Switch, pos2(0.0, f32::from(index) * 80.0));
        wire(&mut state, switch, or, u32::from(index) + 1);
    }
    let table = TruthTable::of(state.diagram()).unwrap();
    assert_eq!((table.inputs.len(), table.rows.len()), (9, 0));
    assert_eq!(TruthTable::of(EditorState::default().diagram()), None);

    let (state, ..) = counted(1.0);
    assert!(TruthTable::of(state.diagram()).unwrap().remembers);
}

#[test]
fn a_line_is_measured_at_any_instant() {
    let mut state = EditorState::default();
    draw_lights(&mut state);
    let mut player = Player::start(state.diagram());
    for _ in 0..9 {
        player.step();
    }
    let clock = &player.traces().all[0];
    let now = player.now();
    let period = clock.period(now).expect("it went up more than twice");
    assert!((period - 1.0 / 3.0).abs() < 0.001, "{period}");
    assert_eq!(clock.period(0.1), None);
    assert_eq!(clock.at(-1.0), None);
    assert_eq!(clock.at(0.0), Some(Reading::Value(0)));
    assert_eq!(clock.at(0.2), Some(Reading::Value(1)));
}

#[test]
fn the_ruler_stays_still_with_the_arrows() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_times();
    let ruler = |harness: &AppHarness| {
        let all = harness.query_all_by_role(egui::accesskit::Role::Slider);
        let names = all.filter_map(|one| one.accesskit_node().label());
        names.into_iter().find(|name| name.starts_with("Instant")).expect("the ruler")
    };
    let first = ruler(&harness);
    harness.get_by_label(&first).focus();
    harness.run();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert_ne!(ruler(&harness), first);
    harness.get_by_label(texts.chips_times_live).click();
    harness.run();
    assert_eq!(ruler(&harness), first);
}
