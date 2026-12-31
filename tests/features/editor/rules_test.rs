use egui::{Pos2, pos2};
use yuragi::core::errors::Failure;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Check, Condition, Diagram, DiagramFile, EditorState, Effect, Event, ObjectId, Rule, ShapeKind,
};

/// A switch and a lamp, and a rule of the switch with a condition.
fn circuit() -> (EditorState, [ObjectId; 2]) {
    let mut state = EditorState::default();
    let switch = state.add_shape(ShapeKind::Switch, pos2(80.0, 40.0));
    let lamp = state.add_shape(ShapeKind::Lamp, pos2(300.0, 40.0));
    state.add_rule(switch);
    let mut rule = state.diagram().rules()[0].clone();
    rule.only_if = Some(Condition { object: lamp, check: Check::Below(20.0) });
    state.set_rule(&rule);
    (state, [switch, lamp])
}

fn read(diagram: &Diagram) -> Result<Diagram, Failure> {
    let text = serde_json::to_string(&DiagramFile::from_diagram(diagram)).unwrap();
    let file: DiagramFile = serde_json::from_str(&text).unwrap();
    file.into_draft().map(|draft| draft.diagram)
}

#[test]
fn a_new_rule_already_does_something() {
    let (state, [switch, lamp]) = circuit();
    let rule = &state.diagram().rules()[0];
    assert_eq!((rule.source, rule.when), (switch, Event::Pressed));
    assert_eq!((rule.target, rule.then), (lamp, Effect::Toggle));
    let mut alone = EditorState::default();
    let figure = alone.add_shape(ShapeKind::Rectangle, Pos2::ZERO);
    alone.add_rule(figure);
    assert_eq!(alone.diagram().rules()[0].then, Effect::Paint(YuragiSwatch::Amber));
}

#[test]
fn rules_and_levels_go_to_the_file_and_back() {
    let (mut state, [_, lamp]) = circuit();
    state.set_level(lamp, 35.0);
    assert_eq!(&read(state.diagram()).unwrap(), state.diagram());
}

#[test]
fn a_rule_leaves_with_any_of_its_objects_and_undo_brings_it_back() {
    for index in 0..2 {
        let (mut state, ids) = circuit();
        state.select([ids[index]]);
        state.delete_selection();
        assert!(state.diagram().rules().is_empty());
        state.undo();
        assert_eq!(state.diagram().rules().len(), 1);
    }
}

#[test]
fn a_copied_circuit_works_by_itself() {
    let (mut state, [switch, _]) = circuit();
    state.select_all();
    state.duplicate_selection();
    let [first, second] = state.diagram().rules() else { panic!("two rules") };
    assert_eq!(first.source, switch);
    let copied = state.selection().ids();
    assert!(second.objects().iter().all(|id| copied.contains(id)), "{second:?}");
}

#[test]
fn a_copy_without_the_other_end_leaves_the_rule_out() {
    let (mut state, [switch, _]) = circuit();
    state.select([switch]);
    state.duplicate_selection();
    assert_eq!(state.diagram().rules().len(), 1);
}

#[test]
fn a_file_with_a_rule_about_nothing_is_refused() {
    let (state, [_, lamp]) = circuit();
    let mut diagram = state.diagram().clone();
    let mut rule = diagram.rules()[0].clone();
    rule.target = ObjectId(99);
    diagram.set_rule(&rule);
    assert_eq!(read(&diagram), Err(Failure::Unreadable));
    rule.target = lamp;
    diagram.set_rule(&Rule { only_if: None, ..rule });
    assert!(read(&diagram).is_ok());
}

#[test]
fn a_test_leaves_the_drawing_as_it_was() {
    let (mut state, [switch, _]) = circuit();
    let before = state.diagram().clone();
    state.start_test();
    state.player_mut().unwrap().press(switch);
    state.stop_test();
    assert_eq!(state.diagram(), &before);
}
