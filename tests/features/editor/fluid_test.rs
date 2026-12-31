//! What changes in one step is seen on its way, and never jumps.

use egui::{Key, Modifiers, Rect, Vec2, vec2};
use yuragi::features::editor::{Animation, EditorState, Moment, ObjectId, Pose, Recipe, Shape};
use yuragi::features::settings::Motion;

use crate::helpers::{AppHarness, Scene};

fn moving() -> AppHarness {
    Scene { motion: Motion::Full, ..Scene::default() }.open_selected()
}

fn editor(harness: &AppHarness) -> &EditorState {
    harness.state().editor()
}

fn selected(harness: &AppHarness) -> &Shape {
    editor(harness).single_shape().unwrap()
}

fn seen(harness: &AppHarness, id: ObjectId) -> Rect {
    editor(harness).stage.frame(editor(harness).diagram().shape(id).unwrap())
}

#[test]
fn an_arrow_and_undo_slide_the_shape() {
    let mut harness = moving();
    harness.run_steps(30);
    let (id, before) = (selected(&harness).id, selected(&harness).frame);
    harness.state_mut().editor_mut().nudge(vec2(200.0, 0.0));
    let mut last = before.left();
    for _ in 0..30 {
        harness.step();
        let now = seen(&harness, id).left();
        assert!(now >= last - 0.01 && now - last < 130.0, "from {last} to {now}");
        last = now;
    }
    assert!(editor(&harness).stage.is_empty(), "it arrives");
    harness.state_mut().editor_mut().undo();
    harness.step();
    let now = seen(&harness, id).left();
    assert!(now > before.left() + 1.0, "it is still on its way back");
    harness.run_steps(30);
    assert_eq!(seen(&harness, id), before);
}

#[test]
fn what_is_new_comes_in_and_what_is_deleted_goes_out() {
    let mut harness = moving();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::ArrowDown);
    harness.step();
    let new = selected(&harness).id;
    assert!(matches!(editor(&harness).stage.moment(new), Some(Moment::Pose(_))));
    harness.run_steps(30);
    harness.state_mut().editor_mut().delete_selection();
    harness.step();
    assert_eq!(editor(&harness).stage.leaving().count(), 1);
    harness.run_steps(30);
    assert!(editor(&harness).stage.is_empty());
}

#[test]
fn an_animation_that_interrupts_another_starts_from_its_pose() {
    let mut harness = moving();
    harness.run_steps(30);
    let id = selected(&harness).id;
    let pose = |harness: &AppHarness| match editor(harness).stage.moment(id) {
        Some(Moment::Pose(pose)) => pose,
        _ => Pose::STILL,
    };
    harness.state_mut().editor_mut().preview(id, Animation::new(Recipe::Slide, 1.0));
    harness.run_steps(12);
    let before = pose(&harness);
    harness.state_mut().editor_mut().preview(id, Animation::new(Recipe::Pop, 1.0));
    let after = pose(&harness);
    let jump = before.numbers().into_iter().zip(after.numbers()).map(|(a, b)| (a - b).abs());
    assert!(jump.fold(0.0, f32::max) < 0.001, "{before:?} and {after:?}");
}

#[test]
fn the_canvas_glides_and_the_middle_stays() {
    let mut harness = moving();
    harness.run_steps(30);
    let camera = editor(&harness).camera;
    let (middle, center) = (camera.view().center(), camera.center());
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Minus);
    let mut zooms = vec![camera.zoom()];
    for _ in 0..30 {
        harness.step();
        let camera = editor(&harness).camera;
        zooms.push(camera.zoom());
        assert!((camera.to_diagram(middle) - center).length() < 0.6, "the middle moved");
    }
    assert!(zooms.windows(2).all(|pair| pair[1] <= pair[0]));
    assert!((zooms[30] - camera.zoom() / 1.25).abs() < 0.001, "{zooms:?}");
    assert!(zooms[2] > zooms[30], "little by little");
}

#[test]
fn with_less_motion_everything_is_in_its_place_at_once() {
    let mut harness = Scene::default().open_selected();
    let id = selected(&harness).id;
    harness.state_mut().editor_mut().nudge(Vec2::splat(64.0));
    assert_eq!(seen(&harness, id), selected(&harness).frame);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::ArrowDown);
    harness.state_mut().editor_mut().delete_selection();
    assert!(editor(&harness).stage.is_empty());
}
