use egui::Key;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::errors::Failure;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    EditorState, FileWidgetRepository, GestureKind, Gestures, Moment, MotionText, OwnAnimation,
    ShapeKind, WidgetRepository,
};
use yuragi::features::settings::Motion;

use crate::helpers::{AppHarness, Scene};

fn texts() -> &'static yuragi::core::l10n::YuragiTexts {
    AppLanguage::English.texts()
}

fn editor(harness: &AppHarness) -> &EditorState {
    harness.state().editor()
}

fn open_gestures(scene: Scene) -> AppHarness {
    let mut harness = scene.open_animation();
    harness.get_by_label(texts().motion_gestures).click();
    harness.run_steps(3);
    harness
}

#[test]
fn a_gesture_can_have_no_animation() {
    let mut harness = open_gestures(Scene::default());
    harness.get_by_role_and_label(Role::ComboBox, texts().motion_appear).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    harness.get_by_label(texts().editor_no_movement).click();
    harness.run();
    assert_eq!(harness.state().library().gestures().appear.kind, GestureKind::Nothing);
    harness.get_by_label(texts().motion_stiff).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(!harness.state().library().gestures().is_soft, "it counts at once");
    harness.get_by_label(texts().settings_done).click();
    harness.run();
    assert!(editor(&harness).animation_editing().is_none());
}

#[test]
fn new_shapes_come_in_with_the_animation_of_the_person() {
    let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_editor();
    let own = OwnAnimation { name: "Mine".into(), ..MotionText::read("0%: x 300%").unwrap() };
    let mut gestures = Gestures::default();
    gestures.appear.kind = GestureKind::Own("Mine".into());
    gestures.leave.kind = GestureKind::Own("Mine".into());
    let library = harness.state_mut().library_mut();
    library.add_animation(&own);
    library.set_gestures(gestures);
    harness.run_steps(2);
    let id =
        harness.state_mut().editor_mut().add_shape(ShapeKind::Ellipse, egui::pos2(300.0, 300.0));
    let Some(Moment::Pose(pose)) = editor(&harness).stage.moment(id) else { panic!("it is still") };
    assert!((pose.offset.x - 3.0).abs() < 0.01, "{pose:?}");
    harness.run_steps(40);
    harness.state_mut().editor_mut().delete_selection();
    harness.run_steps(3);
    let (_, pose) = editor(&harness).stage.leaving().next().unwrap();
    assert!(pose.offset.x > 0.0 && pose.offset.x < 3.0, "backwards: {pose:?}");
}

#[test]
fn one_that_is_gone_moves_nothing() {
    let mut gestures = Gestures::default();
    gestures.appear.kind = GestureKind::Own("Gone".into());
    assert!(gestures.appear.found(&[]).is_none());
}

#[test]
fn they_are_kept_and_wrong_seconds_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("widgets.json");
    let repository = FileWidgetRepository::new(Some(path.clone()));
    let mut library = repository.load().unwrap();
    library.gestures.leave.seconds = 1.5;
    assert_eq!(repository.save(&library), Ok(()));
    assert_eq!(repository.load(), Ok(library));
    let text = std::fs::read_to_string(&path).unwrap().replace("1.5", "-4.0");
    std::fs::write(&path, text).unwrap();
    assert_eq!(repository.load(), Err(Failure::Unreadable));
}
