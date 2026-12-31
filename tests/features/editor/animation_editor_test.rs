use egui::Key;
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use yuragi::core::l10n::{AppLanguage, YuragiTexts};
use yuragi::features::editor::{
    AnimationEditing, BlockKind, CurveTarget, DiagramFile, EditorState, Effect, MotionText,
    OwnAnimation, Recipe, ShapeKind, Slot, copy_of,
};

use crate::helpers::{AppHarness, Scene};

fn texts() -> &'static YuragiTexts {
    AppLanguage::English.texts()
}

fn editing(harness: &AppHarness) -> &AnimationEditing {
    harness.state().editor().animation_editing().unwrap()
}

fn own(name: &str, code: &str) -> OwnAnimation {
    OwnAnimation { name: name.into(), ..MotionText::read(code).unwrap() }
}

#[test]
fn the_points_the_fields_and_the_code_say_the_same() {
    let mut table = AnimationEditing::new(own("Mine", "0%: size 50%\n100%: size 100%"), texts());
    table.add_step(texts());
    assert_eq!((table.chosen(), table.step().unwrap().at), (1, 0.5));
    assert_eq!(table.code().lines().count(), 3);
    let mut step = table.step().unwrap();
    step.pose.scale = egui::vec2(1.4, 0.7);
    step.at = 2.0;
    table.set_step(step, texts());
    assert!((table.step().unwrap().at - 0.99).abs() < 1e-5, "it stays between its neighbors");
    assert!(table.code().contains("99%: width 140%, height 70%"), "{}", table.code());
    table.set_code("0%: turn 90\n40%: tun 5".into());
    assert_eq!(table.problems()[0].line, 2);
    assert_eq!(table.animation.steps.len(), 3, "the last good steps go on");
    assert!(!table.can_save());
    table.set_code("30%: turn 90".into());
    assert_eq!((table.animation.steps.len(), table.chosen()), (1, 0));
    assert!(!table.can_remove());
    table.add_step(texts());
    assert_eq!(table.step().unwrap().at, 1.0, "the end comes first");
}

#[test]
fn it_is_saved_used_and_undone() {
    let mut harness = Scene::default().open_animation();
    assert_eq!(editing(&harness).animation.steps, copy_of(Recipe::Drop).steps, "a copy to change");
    assert_eq!(editing(&harness).animation.name, texts().motion_proposed);
    let editor = harness.state_mut().editor_mut();
    editor.animation_editing_mut().unwrap().animation.name.clear();
    harness.run();
    let save = harness.get_by_label(texts().motion_save);
    assert!(save.accesskit_node().is_disabled(), "it has no name");
    harness.get_by_role_and_label(Role::TextInput, texts().motion_name).focus();
    harness.run();
    harness.get_by_role_and_label(Role::TextInput, texts().motion_name).type_text("Ball");
    harness.run();
    harness.get_by_label(texts().motion_save).click();
    harness.run();
    assert!(harness.state().editor().animation_editing().is_none());
    assert_eq!(harness.state().library().animations()[0].name, "Ball");
    let editor = harness.state().editor();
    let used = editor.single_shape().unwrap().entrance.unwrap();
    assert_eq!(editor.diagram().animations()[&used.own().unwrap()].name, "Ball");
    harness.state_mut().editor_mut().undo();
    let before = harness.state().editor().single_shape().unwrap().entrance.unwrap();
    assert_eq!(before.recipe, Recipe::Drop);
}

#[test]
fn the_keyboard_moves_adds_and_removes_points() {
    let mut harness = Scene::default().open_animation();
    let first = editing(&harness).animation.steps[1];
    harness.get_by_label(&texts().motion_point("50")).focus();
    harness.run();
    for _ in 0..3 {
        harness.key_press(Key::ArrowLeft);
        harness.run();
    }
    let moved = editing(&harness).animation.steps[1];
    assert!((first.at - moved.at - 0.03).abs() < 1e-4, "{moved:?}");
    assert!(editing(&harness).code().contains("47%:"));
    let count = editing(&harness).animation.steps.len();
    harness.key_press(Key::Delete);
    harness.run();
    assert_eq!(editing(&harness).animation.steps.len(), count - 1);
}

#[test]
fn a_point_is_dragged_and_a_mistake_is_explained() {
    let mut harness = Scene::default().open_animation();
    let from = harness.get_by_label(&texts().motion_point("65")).rect().center();
    harness.drag_at(from);
    harness.run();
    harness.hover_at(from + egui::vec2(12.0, 0.0));
    harness.run();
    harness.drop_at(from + egui::vec2(12.0, 0.0));
    harness.run();
    assert!(editing(&harness).animation.steps[2].at > 0.66);
    let editor = harness.state_mut().editor_mut();
    editor.animation_editing_mut().unwrap().set_code("0%: wdth 5%".into());
    harness.run();
    let message = texts().motion_perhaps("1", "wdth", "width");
    assert!(harness.query_by_label(&message).is_some());
}

#[test]
fn escape_and_cancel_change_nothing() {
    let mut harness = Scene::default().open_animation();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().editor().animation_editing().is_none());
    assert!(harness.state().library().animations().is_empty());
}

#[test]
fn it_travels_with_the_file_and_with_the_copies() {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Rectangle, egui::pos2(80.0, 40.0));
    state.use_animation(CurveTarget::Entrance(id), &own("Mine", "50%: turn 30"), Some(0.5));
    let script = state.add_action(id);
    let effect = Effect::Animate(state.diagram().shape(id).unwrap().entrance.unwrap());
    let kind = BlockKind::Do { target: id, effect };
    state.add_block(Slot { script, within: None, index: 0 }, kind).unwrap();
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let file: DiagramFile = serde_json::from_str(&text).unwrap();
    assert_eq!(&file.into_draft().unwrap().diagram, state.diagram());

    // In another diagram, where that number is of another animation.
    let mut other = EditorState::default();
    let there = other.add_shape(ShapeKind::Rectangle, egui::pos2(80.0, 40.0));
    other.use_animation(CurveTarget::Entrance(there), &own("Other", "50%: turn 9"), None);
    other.add_widget(state.diagram(), egui::pos2(400.0, 400.0));
    let new = other.single_shape().unwrap().entrance.unwrap().own().unwrap();
    assert_eq!(other.diagram().animations()[&new].name, "Mine");
    assert_eq!(other.diagram().animations().len(), 2);
    let block = &other.diagram().scripts()[0].blocks[0];
    assert_eq!(block.kind.animation().unwrap().own(), Some(new));
}

#[test]
fn a_file_with_an_animation_that_is_not_there_is_refused() {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Rectangle, egui::pos2(80.0, 40.0));
    state.use_animation(CurveTarget::Entrance(id), &own("Mine", "50%: turn 30"), None);
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let broken = text.replace("\"own\":0", "\"own\":7");
    assert_ne!(text, broken);
    let file: DiagramFile = serde_json::from_str(&broken).unwrap();
    assert!(file.into_draft().is_err());
}

#[test]
fn the_same_name_changes_it_everywhere() {
    let mut state = EditorState::default();
    let ids = [80.0, 480.0].map(|x| state.add_shape(ShapeKind::Rectangle, egui::pos2(x, 40.0)));
    for id in ids {
        state.use_animation(CurveTarget::Entrance(id), &own("Mine", "50%: turn 30"), None);
    }
    state.edit_animation(Some(CurveTarget::Entrance(ids[0])), texts());
    state.animation_editing_mut().unwrap().set_code("50%: turn 60".into());
    assert_eq!(state.save_animation().unwrap().name, "Mine");
    assert_eq!(state.diagram().animations().len(), 1);
    let turn = state.diagram().animations().values().next().unwrap().pose(0.5).turn;
    assert!((turn.to_degrees() - 60.0).abs() < 0.01);
}
