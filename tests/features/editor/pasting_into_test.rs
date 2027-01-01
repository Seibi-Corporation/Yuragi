//! Parts that are copied from an animation and go to another one.

use egui::pos2;
use yuragi::features::editor::{
    Diagram, EditorState, Label, ObjectId, Player, Shape, ShapeKind, StoryKind, TaleKind,
    UnfoldWords,
};

fn words() -> UnfoldWords<'static> {
    UnfoldWords {
        name: "jobs",
        line: &|line| format!("{line:?}"),
        label: &|label| match label {
            Label::Worker => "worker",
            Label::Queue => "queue",
            _ => "other",
        },
        step: &|step| format!("step {step}"),
        buttons: ["back", "play", "next"],
    }
}

fn find(diagram: &Diagram, name: &str) -> ObjectId {
    let called = |shape: &Shape| {
        shape.text == name || shape.tech.as_ref().is_some_and(|tech| tech.name == name)
    };
    diagram.shapes().iter().find(|shape| called(shape)).unwrap().id
}

fn all(diagram: &Diagram) -> Vec<ObjectId> {
    diagram.shapes().iter().map(|shape| shape.id).collect()
}

/// An editor with the queue of jobs, already in pieces.
fn jobs() -> EditorState {
    let mut state = EditorState::default();
    let id = state.add_story(StoryKind::Tale(TaleKind::Jobs), pos2(400.0, 400.0));
    state.take_apart(id, &words());
    state
}

/// Two animations in the same diagram: the queue of jobs, and a shorter one.
fn two() -> (EditorState, Vec<ObjectId>, Vec<ObjectId>) {
    let mut state = jobs();
    let first = all(state.diagram());
    let id = state.add_story(StoryKind::Tale(TaleKind::Topics), pos2(2400.0, 400.0));
    state.take_apart(id, &words());
    let second = state.selection().ids().to_vec();
    (state, first, second)
}

#[test]
fn a_part_of_an_animation_goes_to_another_one() {
    let (mut state, first, second) = two();
    let worker = find(state.diagram(), "worker");
    let steps = state.diagram().states(&second);
    assert!(steps.len() < state.diagram().states(&first).len());
    state.select(first.clone());
    state.show_state(7);
    state.select([worker]);
    state.copy_selection();
    state.select(second.clone());
    state.show_state(2);
    state.select([second[6]]);
    state.paste();
    let new = state.selection().single().unwrap();
    assert!(state.diagram().group_of(new).contains(&second[0]));
    assert_eq!(state.diagram().group_of(worker).len(), first.len());
    let widget = state.diagram().group_of(new);
    assert_eq!(state.diagram().states(&widget), steps, "it brings no other steps");
    assert_eq!(state.diagram().state_now(&widget).id, 2);
    let frame = |state: &EditorState, id| state.diagram().shape(id).unwrap().frame;
    let others = second.iter().filter(|id| !state.diagram().shape(**id).unwrap().is_away());
    assert!(others.into_iter().all(|id| !frame(&state, *id).intersects(frame(&state, new))));
    // It works with the buttons of its new widget.
    let mut player = Player::start(state.diagram());
    let next =
        *second.iter().find(|id| state.diagram().shape(**id).unwrap().text == "next").unwrap();
    player.press(next);
    assert_eq!(player.diagram().state_now(&[new]).id, 3);
    // Once more, beside the one that was pasted.
    state.paste();
    assert_eq!(state.diagram().group_of(new).len(), second.len() + 2);
    state.undo();
    state.undo();
    assert_eq!(state.diagram().shapes().len(), first.len() + second.len());
}

#[test]
fn a_whole_animation_stays_apart_when_it_is_pasted() {
    let (mut state, first, second) = two();
    state.select(first.clone());
    state.copy_selection();
    state.select(second.clone());
    state.paste();
    assert_eq!(state.selection().ids().len(), first.len());
    assert_eq!(state.diagram().group_of(second[0]).len(), second.len());
}

#[test]
fn a_loose_figure_can_join_an_animation() {
    let mut state = jobs();
    let widget = all(state.diagram());
    let figure = state.add_shape(ShapeKind::Ellipse, pos2(2400.0, 0.0));
    state.select([figure]);
    state.copy_selection();
    state.select([widget[6]]);
    state.paste();
    let new = state.selection().single().unwrap();
    assert!(state.diagram().group_of(new).contains(&widget[0]));
    state.show_state(5);
    assert!(!state.diagram().shape(new).unwrap().is_away(), "it is there in every step");
}
