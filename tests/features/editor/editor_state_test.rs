use egui::{Rect, Vec2, pos2, vec2};
use yuragi::core::theme::{YuragiCanvas, YuragiSwatch};
use yuragi::features::editor::{EditorState, ObjectId, ShapeKind, Side};

fn two() -> (EditorState, ObjectId, ObjectId) {
    let mut state = EditorState::default();
    let a = state.add_shape(ShapeKind::Rectangle, pos2(80.0, 40.0));
    let b = state.add_shape(ShapeKind::Ellipse, pos2(480.0, 40.0));
    (state, a, b)
}

fn frame(state: &EditorState, id: ObjectId) -> Rect {
    state.diagram().shape(id).unwrap().frame
}

#[test]
fn undo_and_redo_go_through_every_change() {
    let (mut state, a, b) = two();
    let two_shapes = state.diagram().clone();
    state.select([a, b]);
    state.connect_selection();
    state.set_swatch(YuragiSwatch::Green);
    let end = state.diagram().clone();
    state.undo();
    state.undo();
    assert_eq!(state.diagram(), &two_shapes);
    state.redo();
    state.redo();
    assert_eq!(state.diagram(), &end);
    assert!(!state.history().can_redo());
    for _ in 0..9 {
        state.undo();
    }
    assert!(state.diagram().shapes().is_empty());
}

#[test]
fn a_new_change_forgets_what_was_undone() {
    let (mut state, a, _) = two();
    state.undo();
    state.select([a]);
    state.nudge(Vec2::RIGHT);
    assert!(!state.history().can_redo());
}

#[test]
fn many_nudges_are_one_step_until_the_selection_changes() {
    let (mut state, a, b) = two();
    let start = frame(&state, a);
    state.select([a]);
    for _ in 0..5 {
        state.nudge(Vec2::RIGHT);
    }
    state.select([b]);
    state.nudge(Vec2::RIGHT);
    state.undo();
    assert_eq!(frame(&state, a), start.translate(vec2(5.0, 0.0)));
    state.undo();
    assert_eq!(frame(&state, a), start);
}

#[test]
fn what_changes_nothing_is_not_a_step() {
    let (mut state, a, _) = two();
    state.select([a]);
    state.set_swatch(YuragiSwatch::Paper);
    state.nudge(Vec2::ZERO);
    state.undo();
    assert_eq!(state.diagram().shapes().len(), 1, "undid the last shape");
}

#[test]
fn new_shapes_in_the_same_place_do_not_hide_each_other() {
    let mut state = EditorState::default();
    let ids = [0; 3].map(|_| state.add_shape(ShapeKind::Rectangle, pos2(80.0, 40.0)));
    assert_ne!(frame(&state, ids[0]).min, frame(&state, ids[1]).min);
    assert_ne!(frame(&state, ids[1]).min, frame(&state, ids[2]).min);
}

#[test]
fn a_neighbor_is_connected_alike_and_in_a_free_place() {
    let (mut state, a, _) = two();
    state.select([a]);
    state.set_swatch(YuragiSwatch::Blue);
    let first = state.add_neighbor(a, Side::Bottom).unwrap();
    let second = state.add_neighbor(a, Side::Bottom).unwrap();
    let shape = state.diagram().shape(first).unwrap();
    assert_eq!((shape.kind, shape.swatch), (ShapeKind::Rectangle, YuragiSwatch::Blue));
    assert!(!frame(&state, first).intersects(frame(&state, second)));
    let ends: Vec<_> = state.diagram().connectors().iter().map(|one| (one.from, one.to)).collect();
    assert_eq!(ends, [(a, first), (a, second)]);
    assert_eq!(state.selection().ids(), [second]);
}

#[test]
fn a_copy_brings_its_connectors_and_lands_a_step_away() {
    let (mut state, a, b) = two();
    state.select([a, b]);
    state.connect_selection();
    state.copy_selection();
    state.paste();
    state.paste();
    assert_eq!(state.diagram().shapes().len(), 6);
    assert_eq!(state.diagram().connectors().len(), 3);
    let last = state.diagram().shapes()[4].frame.min;
    assert_eq!(last - frame(&state, a).min, Vec2::splat(2.0 * YuragiCanvas::COPY_STEP));
}

#[test]
fn duplicate_leaves_what_was_copied_before() {
    let (mut state, a, b) = two();
    state.select([a]);
    state.copy_selection();
    state.select([b]);
    state.duplicate_selection();
    state.paste();
    assert_eq!(state.diagram().shapes().last().unwrap().kind, ShapeKind::Rectangle);
}

#[test]
fn duplicating_a_lone_connector_does_nothing() {
    let (mut state, a, b) = two();
    state.select([a, b]);
    state.copy_selection();
    state.connect_selection();
    let connector = state.diagram().connectors()[0].id;
    state.select([connector]);
    state.duplicate_selection();
    assert_eq!(state.diagram().shapes().len(), 2);
}

#[test]
fn undo_leaves_nothing_selected_that_is_gone() {
    let (mut state, ..) = two();
    state.undo();
    assert!(state.selection().is_empty());
}

#[test]
fn a_text_is_kept_and_its_shape_grows_to_show_it() {
    let (mut state, a, _) = two();
    state.start_text(a, Some("Start ".into()));
    state.finish_text(121.0);
    let shape = state.diagram().shape(a).unwrap();
    assert_eq!(shape.text, "Start");
    assert_eq!(shape.frame.height(), 128.0);
    state.start_text(a, Some("Other".into()));
    state.cancel_text();
    assert_eq!(state.diagram().shape(a).unwrap().text, "Start");
}
