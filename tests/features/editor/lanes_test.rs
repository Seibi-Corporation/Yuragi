//! Lanes: together, in order, and with what they hold.

use egui::{Rect, Vec2, pos2, vec2};
use yuragi::features::editor::{EditorState, Grip, ObjectId, Pools, ShapeKind, Side};

use crate::helpers::lane_scenes::draw_lanes;

fn frame(state: &EditorState, id: ObjectId) -> Rect {
    state.diagram().shape(id).unwrap().frame
}

/// Each one begins where the one before ends, and is as wide.
fn are_together(state: &EditorState, lanes: &[ObjectId]) {
    for pair in lanes.windows(2) {
        let [one, two] = [frame(state, pair[0]), frame(state, pair[1])];
        assert!((one.bottom() - two.top()).abs() < 0.01, "{one} {two}");
        assert_eq!((one.left(), one.width()), (two.left(), two.width()));
    }
    assert_eq!(Pools::stack(state.diagram(), lanes[0]), lanes);
}

fn in_lane(state: &EditorState, lane: ObjectId, step: ObjectId) -> bool {
    Pools::inside(state.diagram(), lane).contains(&step)
}

#[test]
fn a_new_one_goes_after_and_makes_room() {
    let mut state = EditorState::default();
    let (lanes, steps) = draw_lanes(&mut state);
    are_together(&state, &lanes);
    let was = frame(&state, steps[1]);
    let new = state.add_neighbor(lanes[0], Side::Bottom).unwrap();
    are_together(&state, &[lanes[0], new, lanes[1], lanes[2]]);
    assert!(in_lane(&state, lanes[1], steps[1]));
    assert!(frame(&state, steps[1]).top() > was.top() + 100.0);
    // To its sides there is nothing to add.
    assert_eq!(state.add_neighbor(lanes[0], Side::Right), None);
    state.undo();
    are_together(&state, &lanes);
    assert_eq!(frame(&state, steps[1]), was);
}

#[test]
fn they_move_as_one() {
    let mut state = EditorState::default();
    let (lanes, steps) = draw_lanes(&mut state);
    let before: Vec<_> = state.diagram().shapes().iter().map(|one| (one.id, one.frame)).collect();
    let by = vec2(96.0, 48.0);
    state.select([lanes[1]]);
    let start = frame(&state, lanes[1]).left_center();
    state.start_move(start);
    state.drag_to(start + by, true, false);
    state.finish_gesture(start + by, None);
    let all_moved = |state: &EditorState, by: Vec2| {
        before.iter().all(|(id, was)| frame(state, *id).min.distance(was.min + by) < 0.01)
    };
    assert!(all_moved(&state, by));
    // With the keys too, and once for each thing.
    state.nudge(vec2(-96.0, -48.0));
    assert!(all_moved(&state, Vec2::ZERO));
    // A step alone goes alone.
    state.select([steps[1]]);
    state.nudge(vec2(24.0, 0.0));
    are_together(&state, &lanes);
    assert!(!all_moved(&state, Vec2::ZERO));
}

#[test]
fn the_rest_follow_the_one_that_is_pulled() {
    let mut state = EditorState::default();
    let (lanes, steps) = draw_lanes(&mut state);
    let was = frame(&state, lanes[1]);
    state.select([lanes[1]]);
    let corner = was.right_bottom();
    state.start_resize(lanes[1], Grip { x: 1, y: 1 }, corner);
    for part in [0.3, 0.7, 1.0] {
        state.drag_to(corner + vec2(120.0, 72.0) * part, true, false);
        are_together(&state, &lanes);
    }
    state.finish_gesture(corner + vec2(120.0, 72.0), None);
    are_together(&state, &lanes);
    assert!((frame(&state, lanes[0]).width() - was.width() - 120.0).abs() < 0.01);
    assert!((frame(&state, lanes[1]).height() - was.height() - 72.0).abs() < 0.01);
    for (lane, step) in [(0, 0), (1, 1), (1, 2), (2, 3), (0, 4)] {
        assert!(in_lane(&state, lanes[lane], steps[step]));
    }
}

#[test]
fn one_changes_its_place_with_what_it_holds() {
    let mut state = EditorState::default();
    let (lanes, steps) = draw_lanes(&mut state);
    state.reorder_lane(lanes[2], true);
    are_together(&state, &[lanes[0], lanes[2], lanes[1]]);
    assert!(in_lane(&state, lanes[2], steps[3]));
    assert!(in_lane(&state, lanes[1], steps[1]));
    let same = state.diagram().clone();
    state.reorder_lane(lanes[0], true);
    assert_eq!(state.diagram(), &same, "the first one stays");
}

#[test]
fn it_leaves_with_what_it_holds() {
    let mut state = EditorState::default();
    let (lanes, steps) = draw_lanes(&mut state);
    state.select([lanes[1]]);
    state.delete_selection();
    are_together(&state, &[lanes[0], lanes[2]]);
    assert!(state.diagram().shape(steps[1]).is_none());
    assert!(in_lane(&state, lanes[2], steps[3]));
    state.undo();
    are_together(&state, &lanes);
}

#[test]
fn a_copy_has_what_it_holds() {
    let mut state = EditorState::default();
    let (lanes, _) = draw_lanes(&mut state);
    let count = state.diagram().shapes().len();
    state.select([lanes[1]]);
    state.duplicate_selection();
    assert_eq!(state.diagram().shapes().len(), count + 3);
}

#[test]
fn columns_are_the_same_on_their_side() {
    let mut state = EditorState::default();
    let first = state.add_filled(ShapeKind::LaneDown, "Uno".to_owned(), pos2(0.0, 0.0));
    let second = state.add_neighbor(first, Side::Right).unwrap();
    let [one, two] = [frame(&state, first), frame(&state, second)];
    assert!((one.right() - two.left()).abs() < 0.01);
    assert_eq!((one.top(), one.height()), (two.top(), two.height()));
    state.set_frame(first, one.with_max_x(one.right() + 60.0));
    assert!((frame(&state, first).right() - frame(&state, second).left()).abs() < 0.01);
}
