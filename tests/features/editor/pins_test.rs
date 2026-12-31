//! Pins: where the connectors arrive, and the ways that reach them.

use egui::{Pos2, Vec2, pos2, vec2};
use yuragi::features::editor::{
    ConnectorRoute, DiagramFile, EditorState, End, Flow, ObjectId, ShapeKind, Side,
};

fn chips(state: &mut EditorState) -> [ObjectId; 2] {
    let ids = [100.0, 500.0].map(|x| state.add_shape(ShapeKind::Rectangle, pos2(x, 100.0)));
    for id in ids {
        state.add_pin(id, Flow::In);
        state.add_pin(id, Flow::In);
        state.add_pin(id, Flow::Out);
    }
    ids
}

fn place(state: &EditorState, id: ObjectId, pin: u32) -> Pos2 {
    let shape = state.diagram().shape(id).unwrap();
    shape.pin(Some(pin)).unwrap().place(shape.frame)
}

fn join(state: &mut EditorState, from: (ObjectId, u32), to: (ObjectId, u32)) {
    let (start, end) = (place(state, from.0, from.1), place(state, to.0, to.1));
    state.start_connector(End { shape: from.0, pin: Some(from.1) }, start);
    state.drag_to(end, false, false);
    state.finish_gesture(end, None);
}

#[test]
fn the_pins_of_a_side_share_its_room() {
    let mut state = EditorState::default();
    let [one, _] = chips(&mut state);
    let pins = &state.diagram().shape(one).unwrap().pins;
    let found: Vec<_> = pins.iter().map(|pin| (pin.side, pin.along)).collect();
    let third = 1.0 / 3.0;
    assert_eq!(found, [(Side::Left, third), (Side::Left, 2.0 * third), (Side::Right, 0.5)]);
}

#[test]
fn a_connector_goes_from_pin_to_pin_the_right_way() {
    let mut state = EditorState::default();
    let [one, two] = chips(&mut state);
    join(&mut state, (one, 3), (two, 2));
    // Drawn backwards: from the input to the output.
    join(&mut state, (two, 1), (one, 3));
    let ends: Vec<_> = state
        .diagram()
        .connectors()
        .iter()
        .map(|one| (one.from, one.from_pin, one.to, one.to_pin))
        .collect();
    assert_eq!(ends, [(one, Some(3), two, Some(2)), (one, Some(3), two, Some(1))]);
    join(&mut state, (one, 3), (two, 2));
    assert_eq!(state.diagram().connectors().len(), 2, "not twice the same");
}

#[test]
fn every_way_starts_and_ends_at_its_pins_and_only_turns_square() {
    for out in Side::ALL {
        for into in Side::ALL {
            for to in [vec2(300.0, 0.0), vec2(-300.0, 80.0), vec2(40.0, 300.0), vec2(90.0, -200.0)]
            {
                let (start, end) = (pos2(0.0, 0.0), pos2(0.0, 0.0) + to);
                let route = ConnectorRoute::joined((start, out), (end, into));
                let case = format!("{out:?} {into:?} {to:?}: {route:?}");
                assert_eq!((route[0], *route.last().unwrap()), (start, end), "{case}");
                for pair in route.windows(2) {
                    let step = pair[1] - pair[0];
                    assert!(step.x.abs() < 1.0 || step.y.abs() < 1.0, "{case}");
                }
                let first: Vec2 = route[1] - route[0];
                assert!(first.dot(out.direction()) > 0.0, "it leaves straight: {case}");
                let last = route[route.len() - 2] - end;
                assert!(last.dot(into.direction()) > 0.0, "it arrives straight: {case}");
            }
        }
    }
}

#[test]
fn a_pin_that_goes_away_leaves_its_connector_on_the_side() {
    let mut state = EditorState::default();
    let [one, two] = chips(&mut state);
    join(&mut state, (one, 3), (two, 2));
    state.remove_pin(two, 2);
    let connector = &state.diagram().connectors()[0];
    assert_eq!((connector.from_pin, connector.to_pin), (Some(3), None));
}

#[test]
fn pins_go_in_the_file_and_a_connector_needs_its_own() {
    let mut state = EditorState::default();
    let [one, two] = chips(&mut state);
    join(&mut state, (one, 3), (two, 2));
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = |text: &str| {
        serde_json::from_str::<DiagramFile>(text).unwrap().into_draft().map(|draft| draft.diagram)
    };
    assert_eq!(&read(&text).unwrap(), state.diagram());
    assert!(read(&text.replace("\"to_pin\":2", "\"to_pin\":9")).is_err());
    assert!(read(&text.replace("\"along\":0.5", "\"along\":7.5")).is_err());
}
