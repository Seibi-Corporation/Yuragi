use egui::{Pos2, pos2, vec2};
use yuragi::features::editor::{Diagram, EditorState, ObjectId};

use crate::helpers::sample_diagram::draw_sample;

/// The sample with its first two shapes in a group.
fn grouped() -> (EditorState, [ObjectId; 2]) {
    let mut state = EditorState::default();
    let pair = draw_sample(&mut state);
    state.select(pair);
    state.group_selection();
    state.select([]);
    (state, pair)
}

fn sample() -> Diagram {
    let mut state = EditorState::default();
    draw_sample(&mut state);
    state.diagram().clone()
}

#[test]
fn choosing_one_takes_its_group_and_again_only_that_one() {
    let (mut state, [a, b]) = grouped();
    state.choose(b);
    assert_eq!(state.selection().ids(), [a, b]);
    state.choose(b);
    assert_eq!(state.selection().ids(), [b]);
    state.choose(b);
    assert_eq!(state.selection().ids(), [a, b]);
}

#[test]
fn shift_adds_and_takes_out_the_whole_group() {
    let (mut state, [a, b]) = grouped();
    let other = state.diagram().shapes()[2].id;
    state.select([other]);
    state.toggle_selected(a);
    assert_eq!(state.selection().ids(), [other, a, b]);
    state.toggle_selected(b);
    assert_eq!(state.selection().ids(), [other]);
}

#[test]
fn a_box_that_touches_one_takes_the_group() {
    let (mut state, [a, b]) = grouped();
    state.start_marquee(Pos2::ZERO, false);
    state.drag_to(pos2(60.0, 60.0), false, false);
    assert_eq!(state.selection().ids(), [a, b]);
}

#[test]
fn grouping_is_offered_only_when_it_does_something() {
    let (mut state, [a, b]) = grouped();
    state.select([a]);
    assert!(!state.can_group() && state.can_ungroup());
    state.select([a, b]);
    assert!(!state.can_group(), "they are one already");
    state.ungroup_selection();
    assert!(state.can_group() && !state.can_ungroup());
    state.undo();
    assert!(state.can_ungroup());
}

#[test]
fn a_copy_of_a_group_is_another_group() {
    let (mut state, [a, _]) = grouped();
    state.choose(a);
    state.duplicate_selection();
    let copy = state.selection().ids().to_vec();
    assert_eq!(state.diagram().group_of(copy[0]), copy);
    assert_ne!(copy[0], a);
}

#[test]
fn a_widget_comes_whole_around_the_point_as_one_group() {
    let mut state = EditorState::default();
    let content = sample();
    state.add_widget(&content, pos2(1000.0, 500.0));
    state.add_widget(&content, pos2(1000.0, 500.0));
    assert_eq!(state.diagram().shapes().len(), 8);
    assert_eq!(state.diagram().connectors().len(), 6);
    let second = state.selection().ids().to_vec();
    assert_eq!(state.diagram().group_of(second[0]), second);
    let first = state.diagram().shapes()[0].clone();
    let copied = state.diagram().shape(second[0]).unwrap();
    assert!(first.frame.min.distance(copied.frame.min) > 1.0, "they do not hide each other");
    let drawn = &content.shapes()[0];
    let center = content.bounds().unwrap().center() - drawn.frame.center();
    assert!((pos2(1000.0, 500.0) - first.frame.center() - center).length() < 8.0);
    state.undo();
    assert_eq!(state.diagram().shapes().len(), 4, "it is one step");
}

#[test]
fn a_widget_of_one_shape_needs_no_group() {
    let mut state = EditorState::default();
    let whole = sample();
    state.add_widget(&whole.only(&[whole.shapes()[0].id]), Pos2::ZERO + vec2(80.0, 40.0));
    assert!(!state.can_ungroup());
}
