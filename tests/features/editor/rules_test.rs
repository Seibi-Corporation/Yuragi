use egui::{Pos2, pos2};
use yuragi::core::errors::Failure;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    BlockKind, Check, Condition, Diagram, DiagramFile, EditorState, Effect, Event, ObjectId,
    ShapeKind, Slot,
};

/// A switch and a lamp, and a rule of the switch with a condition.
fn circuit() -> (EditorState, [ObjectId; 2]) {
    let mut state = EditorState::default();
    let switch = state.add_shape(ShapeKind::Switch, pos2(80.0, 40.0));
    let lamp = state.add_shape(ShapeKind::Lamp, pos2(300.0, 40.0));
    let script = state.add_action(switch);
    let condition = Condition { object: lamp, check: Check::Below(20.0) };
    let kind = BlockKind::If { condition, blocks: vec![], otherwise: None };
    let holder = state.add_block(Slot { script, within: None, index: 0 }, kind).unwrap();
    let inside = Slot { script, within: Some((holder, false)), index: 0 };
    let action = state.diagram().scripts()[0].blocks[1].id;
    assert!(state.move_block(action, inside));
    (state, [switch, lamp])
}

fn read(diagram: &Diagram) -> Result<Diagram, Failure> {
    let text = serde_json::to_string(&DiagramFile::from_diagram(diagram)).unwrap();
    let file: DiagramFile = serde_json::from_str(&text).unwrap();
    file.into_draft().map(|draft| draft.diagram)
}

#[test]
fn a_new_rule_already_does_something() {
    let mut state = EditorState::default();
    let switch = state.add_shape(ShapeKind::Switch, pos2(80.0, 40.0));
    let lamp = state.add_shape(ShapeKind::Lamp, pos2(300.0, 40.0));
    state.add_action(switch);
    let script = &state.diagram().scripts()[0];
    assert_eq!((script.source, script.when), (switch, Event::Pressed));
    assert_eq!(script.blocks[0].kind, BlockKind::Do { target: lamp, effect: Effect::Toggle });
    let mut alone = EditorState::default();
    let figure = alone.add_shape(ShapeKind::Rectangle, Pos2::ZERO);
    alone.add_action(figure);
    let paint = BlockKind::Do { target: figure, effect: Effect::Paint(YuragiSwatch::Amber) };
    assert_eq!(alone.diagram().scripts()[0].blocks[0].kind, paint);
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
        assert!(state.diagram().scripts().is_empty());
        state.undo();
        assert_eq!(state.diagram().scripts().len(), 1);
    }
}

#[test]
fn a_copied_circuit_works_by_itself() {
    let (mut state, [switch, _]) = circuit();
    state.select_all();
    state.duplicate_selection();
    let [first, second] = state.diagram().scripts() else { panic!("two scripts") };
    assert_eq!(first.source, switch);
    let copied = state.selection().ids();
    second.visit(&mut |block| {
        assert!(block.kind.objects().iter().all(|id| copied.contains(id)), "{second:?}");
    });
}

#[test]
fn a_copy_without_the_other_end_leaves_the_rule_out() {
    let (mut state, [switch, _]) = circuit();
    state.select([switch]);
    state.duplicate_selection();
    assert_eq!(state.diagram().scripts().len(), 1);
}

#[test]
fn a_file_with_a_rule_about_nothing_is_refused() {
    let (state, [_, lamp]) = circuit();
    let mut diagram = state.diagram().clone();
    let holder = diagram.scripts()[0].blocks[0].id;
    let wrong = |target| BlockKind::Do { target, effect: Effect::Toggle };
    diagram.set_block(holder, wrong(ObjectId(99)));
    assert_eq!(read(&diagram), Err(Failure::Unreadable));
    diagram.set_block(holder, wrong(lamp));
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
