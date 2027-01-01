//! An open template: it plays by itself, and its pieces are free.

use egui::pos2;
use yuragi::features::editor::{
    Diagram, EditorState, Label, ObjectId, Player, Shape, Story, StoryKind, TaleKind, UnfoldWords,
    unfold,
};

fn words() -> UnfoldWords<'static> {
    UnfoldWords {
        label: &|label| match label {
            Label::Worker => "worker",
            Label::Queue => "queue",
            _ => "other",
        },
        step: &|step| format!("step {step}"),
    }
}

fn pieces(kind: StoryKind) -> Diagram {
    unfold(&Story::new(kind), &words())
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

#[test]
fn a_template_plays_by_itself_and_begins_again() {
    let diagram = pieces(StoryKind::Tale(TaleKind::Topics));
    let ids = all(&diagram);
    let last = diagram.states(&ids).len() as u32 - 1;
    let mut player = Player::start(&diagram);
    let mut seen = Vec::new();
    for picture in 0..600 {
        player.go_on(f64::from(picture) / 20.0);
        let now = player.diagram().state_now(&ids).id;
        if seen.last() != Some(&now) {
            seen.push(now);
        }
    }
    let round: Vec<_> = (0..=last).collect();
    let again: Vec<_> = round.iter().cycle().take(seen.len()).copied().collect();
    assert!(seen.len() > 2 * round.len(), "{seen:?}");
    assert_eq!(seen[1..], again[1..], "one by one, and around");
}

#[test]
fn any_piece_can_go_and_the_rest_still_moves() {
    let mut state = jobs();
    let first = state.diagram().scripts()[0].source;
    state.choose(first);
    assert_eq!(state.selection().ids(), [first], "its pieces are taken one by one");
    state.delete_selection();
    assert_eq!(state.diagram().scripts().len(), 1);
    assert!(state.diagram().is_open(find(state.diagram(), "worker")));
    state.select(all(state.diagram()));
    state.delete_selection();
    assert!(state.diagram().scripts().is_empty());
}

#[test]
fn a_copied_piece_does_not_move_it_twice() {
    let mut state = jobs();
    state.select([state.diagram().scripts()[0].source]);
    state.add_like();
    assert_eq!(state.diagram().scripts().len(), 1);
}

#[test]
fn another_worker_touches_nothing_in_any_state() {
    let mut state = jobs();
    let worker = find(state.diagram(), "worker");
    let others = all(state.diagram());
    state.select([worker]);
    state.add_like();
    let new = state.selection().single().unwrap();
    let place = state.diagram().shape(new).unwrap().frame.expand(16.0);
    for id in others {
        let shape = state.diagram().shape(id).unwrap();
        assert!(shape.places().all(|other| !other.intersects(place)), "{}", shape.text);
    }
}
