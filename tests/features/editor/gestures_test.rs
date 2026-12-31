use egui::{Pos2, Rect, pos2, vec2};
use yuragi::core::theme::YuragiCanvas;
use yuragi::features::editor::{EditorState, Gesture, Grip, ObjectId, ShapeKind};

/// A shape of 160 by 80 with its corner at zero.
fn one() -> (EditorState, ObjectId) {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Rectangle, pos2(80.0, 40.0));
    (state, id)
}

fn frame(state: &EditorState, id: ObjectId) -> Rect {
    state.diagram().shape(id).unwrap().frame
}

#[test]
fn a_whole_drag_is_one_step() {
    let (mut state, id) = one();
    state.start_move(pos2(10.0, 10.0));
    for x in [30.0, 60.0, 115.0] {
        state.drag_to(pos2(x, 10.0), false, false);
    }
    state.finish_gesture(pos2(115.0, 10.0), None);
    assert_eq!(frame(&state, id).min, pos2(104.0, 0.0), "on the grid");
    state.undo();
    assert_eq!(frame(&state, id).min, Pos2::ZERO);
}

#[test]
fn a_free_drag_ignores_the_grid() {
    let (mut state, id) = one();
    state.start_move(Pos2::ZERO);
    state.drag_to(pos2(13.0, 3.0), true, false);
    assert_eq!(frame(&state, id).min, pos2(13.0, 3.0));
}

#[test]
fn a_cancelled_drag_leaves_no_trace() {
    let (mut state, id) = one();
    let before = state.diagram().clone();
    state.start_move(Pos2::ZERO);
    state.drag_to(pos2(300.0, 300.0), false, false);
    state.cancel_gesture();
    assert_eq!(state.diagram(), &before);
    state.undo();
    assert!(state.diagram().shape(id).is_none(), "undid the shape, not the drag");
}

#[test]
fn a_corner_resizes_and_the_opposite_one_stays() {
    let (mut state, id) = one();
    state.start_resize(id, Grip { x: -1, y: -1 }, Pos2::ZERO);
    state.drag_to(pos2(-40.0, 16.0), false, false);
    assert_eq!(frame(&state, id), Rect::from_min_max(pos2(-40.0, 16.0), pos2(160.0, 80.0)));
    state.drag_to(pos2(900.0, 900.0), false, false);
    assert_eq!(frame(&state, id).size(), vec2(1.0, 1.0) * YuragiCanvas::SHAPE_MIN);
}

#[test]
fn an_even_resize_keeps_the_proportion() {
    let (mut state, id) = one();
    state.start_resize(id, Grip { x: 1, y: 1 }, pos2(160.0, 80.0));
    state.drag_to(pos2(320.0, 90.0), false, true);
    assert_eq!(frame(&state, id), Rect::from_min_size(Pos2::ZERO, vec2(320.0, 160.0)));
}

#[test]
fn a_connector_joins_the_shape_it_falls_on() {
    let (mut state, a) = one();
    let b = state.add_shape(ShapeKind::Ellipse, pos2(480.0, 40.0));
    state.start_connector(a, pos2(160.0, 40.0));
    state.finish_gesture(pos2(480.0, 40.0), Some(b));
    let one = &state.diagram().connectors()[0];
    assert_eq!((one.from, one.to), (a, b));
}

#[test]
fn a_connector_that_falls_on_nothing_adds_the_shape() {
    let (mut state, a) = one();
    state.start_connector(a, pos2(160.0, 40.0));
    state.finish_gesture(pos2(400.0, 300.0), None);
    let new = state.selection().single().unwrap();
    assert!(frame(&state, new).contains(pos2(400.0, 300.0)));
    assert_eq!(state.diagram().connectors()[0].to, new);
    state.undo();
    assert_eq!(state.diagram().shapes().len(), 1, "both are one step");
}

#[test]
fn a_box_selects_what_it_touches_and_keeps_the_rest_with_shift() {
    let (mut state, a) = one();
    let b = state.add_shape(ShapeKind::Ellipse, pos2(480.0, 40.0));
    state.start_marquee(pos2(-10.0, -10.0), false);
    state.drag_to(pos2(20.0, 20.0), false, false);
    state.finish_gesture(pos2(20.0, 20.0), None);
    assert_eq!(state.selection().ids(), [a]);
    state.start_marquee(pos2(390.0, -10.0), true);
    state.drag_to(pos2(450.0, 50.0), false, false);
    assert!(matches!(state.gesture(), Some(Gesture::Marquee { .. })));
    state.finish_gesture(pos2(450.0, 50.0), None);
    assert_eq!(state.selection().ids(), [a, b]);
}
