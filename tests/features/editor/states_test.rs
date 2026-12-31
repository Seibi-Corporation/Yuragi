//! The states of a widget, and its parts that come in one by one.

use egui::{Rect, Vec2, pos2, vec2};
use yuragi::core::motion::YuragiCurve;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Animation, BlockKind, Cue, Diagram, DiagramFile, EditorState, Effect, Event, ObjectId, Order,
    Parade, Player, Recipe, ShapeKind, Slot, StateTag,
};

/// A track and its knob, as one widget, with a state where it is on.
fn toggle(state: &mut EditorState) -> [ObjectId; 2] {
    let track = state.add_shape(ShapeKind::Rounded, pos2(100.0, 100.0));
    let knob = state.add_shape(ShapeKind::Ellipse, pos2(60.0, 100.0));
    state.set_frame(knob, Rect::from_min_size(pos2(24.0, 64.0), Vec2::splat(64.0)));
    state.select([track, knob]);
    state.group_selection();
    state.add_state("on");
    state.select([track]);
    state.set_swatch(YuragiSwatch::Green);
    state.select([knob]);
    state.nudge(vec2(64.0, 0.0));
    state.select([track, knob]);
    [track, knob]
}

fn left(diagram: &Diagram, id: ObjectId) -> f32 {
    diagram.shape(id).unwrap().frame.left()
}

#[test]
fn each_state_keeps_what_was_drawn_in_it() {
    let mut state = EditorState::default();
    let [track, knob] = toggle(&mut state);
    assert_eq!(left(state.diagram(), knob), 88.0);
    state.show_state(0);
    assert_eq!(left(state.diagram(), knob), 24.0);
    assert_eq!(state.diagram().shape(track).unwrap().swatch, YuragiSwatch::default());
    state.show_state(1);
    assert_eq!(left(state.diagram(), knob), 88.0);
    assert_eq!(state.diagram().shape(track).unwrap().swatch, YuragiSwatch::Green);
    state.undo();
    assert_eq!(left(state.diagram(), knob), 24.0);
}

#[test]
fn a_widget_that_moves_whole_takes_its_states() {
    let mut state = EditorState::default();
    let [_, knob] = toggle(&mut state);
    state.start_move(pos2(0.0, 0.0));
    state.drag_to(pos2(200.0, 0.0), true, false);
    state.finish_gesture(pos2(200.0, 0.0), None);
    state.show_state(0);
    assert_eq!(left(state.diagram(), knob), 224.0);
    state.duplicate_selection();
    let copy = *state.selection().ids().last().unwrap();
    let by = left(state.diagram(), copy) - 224.0;
    state.show_state(1);
    assert_eq!(left(state.diagram(), copy), 288.0 + by, "the copy has its own");
}

#[test]
fn a_state_has_a_name_and_can_go_away() {
    let mut state = EditorState::default();
    let ids = toggle(&mut state);
    state.rename_state(&StateTag { id: 1, name: "encendido".into() });
    let names: Vec<_> = state.diagram().states(&ids).into_iter().map(|tag| tag.name).collect();
    assert_eq!(names, ["", "encendido"]);
    state.remove_state(1);
    assert_eq!(state.diagram().states(&ids).len(), 1);
    assert_eq!(left(state.diagram(), ids[1]), 24.0, "back to the first one");
}

#[test]
fn a_block_goes_from_one_state_to_another() {
    let mut state = EditorState::default();
    let [track, knob] = toggle(&mut state);
    state.show_state(0);
    let script = state.add_script(track, Event::Pressed);
    let effect = Effect::GoTo { state: 1, seconds: 0.4, curve: YuragiCurve::EASE_IN_OUT };
    let slot = Slot { script, within: None, index: 0 };
    state.add_block(slot, BlockKind::Do { target: track, effect });
    let mut player = Player::start(state.diagram());
    player.press(track);
    assert_eq!(left(player.diagram(), knob), 88.0);
    let morphs = player.take_cues().into_iter().filter(|cue| matches!(cue, Cue::Morph { .. }));
    assert_eq!(morphs.count(), 2);
    assert_eq!(left(state.diagram(), knob), 24.0, "the drawing stays");
}

#[test]
fn states_and_waits_go_in_the_file() {
    let mut state = EditorState::default();
    let ids = toggle(&mut state);
    state.set_asked(ids[0], true);
    state.set_name(ids[1], "perilla");
    state.parade(Parade::default());
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let file: DiagramFile = serde_json::from_str(&text).unwrap();
    assert_eq!(&file.into_draft().unwrap().diagram, state.diagram());
    let wrong = text.replacen("\"tag\":{\"id\":0", "\"tag\":{\"id\":1", 1);
    assert_ne!(wrong, text);
    let file: DiagramFile = serde_json::from_str(&wrong).unwrap();
    assert!(file.into_draft().is_err(), "two states with one number");
}

#[test]
fn the_parts_come_in_by_their_order() {
    let mut state = EditorState::default();
    let ids = [300.0, 0.0, 600.0].map(|x| state.add_shape(ShapeKind::Rectangle, pos2(x, 0.0)));
    state.select(ids);
    let animation = Animation::new(Recipe::Fade, 0.5);
    for (order, expected) in [
        (Order::AsDrawn, [0.0, 0.2, 0.4]),
        (Order::Backwards, [0.4, 0.2, 0.0]),
        (Order::LeftToRight, [0.2, 0.0, 0.4]),
        (Order::TopToBottom, [0.0, 0.2, 0.4]),
    ] {
        state.parade(Parade { animation, gap: 0.2, order });
        let delays = ids.map(|id| state.diagram().shape(id).unwrap().entrance.unwrap().delay);
        for (found, expected) in delays.into_iter().zip(expected) {
            assert!((found - expected).abs() < 0.001, "{order:?}: {delays:?}");
        }
    }
}
