//! What is dragged at once moves as one thing.

use egui::{Pos2, pos2};
use yuragi::features::editor::{
    GestureKind, Gestures, Moment, ObjectId, Pose, Recipe, ShapeKind, TrickKind,
};
use yuragi::features::settings::Motion;

use crate::helpers::{AppHarness, Scene};

/// Two joined shapes that are dragged, and the pose of each one.
fn dragged(carry: Recipe, land: Recipe) -> (AppHarness, [ObjectId; 2]) {
    let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_editor();
    let mut gestures = Gestures::default();
    gestures.carry.kind = GestureKind::Recipe(carry);
    gestures.land.kind = GestureKind::Recipe(land);
    harness.state_mut().library_mut().set_gestures(gestures);
    harness.run_steps(2);
    let editor = harness.state_mut().editor_mut();
    let ids = [0.0, 300.0].map(|x| editor.add_shape(ShapeKind::Rounded, pos2(x, 100.0)));
    editor.select(ids);
    editor.connect_selection();
    harness.run_steps(40);
    let editor = harness.state_mut().editor_mut();
    editor.select(ids);
    editor.start_move(pos2(0.0, 0.0));
    for step in 1..=4_u8 {
        harness.state_mut().editor_mut().drag_to(pos2(f32::from(step) * 40.0, 0.0), true, false);
        harness.run_steps(1);
    }
    (harness, ids)
}

fn pose(harness: &AppHarness, id: ObjectId) -> Pose {
    match harness.state().editor().stage.moment(id) {
        Some(Moment::Pose(pose)) => pose,
        other => panic!("{other:?}"),
    }
}

fn seen(harness: &AppHarness, id: ObjectId) -> Pos2 {
    let editor = harness.state().editor();
    editor.stage.seen(editor.diagram().shape(id).unwrap()).center()
}

fn rest(harness: &AppHarness, id: ObjectId) -> Pos2 {
    harness.state().editor().diagram().shape(id).unwrap().frame.center()
}

#[test]
fn the_sparks_come_out_of_all_and_only_once() {
    let (harness, ids) = dragged(Recipe::Trick(TrickKind::Sparks), Recipe::Pop);
    let poses = ids.map(|id| pose(&harness, id));
    let tricks: Vec<_> = poses.iter().filter_map(|pose| pose.trick).collect();
    assert_eq!(tricks.len(), 1, "{poses:?}");
    let whole = tricks[0].whole.unwrap();
    assert!(whole.size.x > 400.0, "around both: {whole:?}");
}

#[test]
fn they_jump_and_grow_around_the_same_middle() {
    let (mut harness, ids) = dragged(Recipe::Fade, Recipe::Pulse);
    let editor = harness.state_mut().editor_mut();
    editor.finish_gesture(pos2(160.0, 0.0), None);
    harness.run_steps(10);
    let [one, two] = ids.map(|id| (seen(&harness, id), rest(&harness, id)));
    let (apart, was) = (two.0.x - one.0.x, two.1.x - one.1.x);
    assert!(apart > was * 1.02, "they go away from each other: {apart} and {was}");
    let middle = (one.0 + two.0.to_vec2()) / 2.0 - (one.1 + two.1.to_vec2()) / 2.0;
    assert!(middle.length() < 1.0, "and the middle stays: {middle:?}");
    // Then all of it rests where it should.
    harness.run_steps(60);
    for id in ids {
        assert!(harness.state().editor().stage.moment(id).is_none());
        assert!((seen(&harness, id) - rest(&harness, id)).length() < 0.1);
    }
}

#[test]
fn the_faster_it_goes_the_more_all_of_it_leans() {
    let lean = |step: f32| {
        let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_editor();
        let editor = harness.state_mut().editor_mut();
        let ids = [0.0, 300.0].map(|x| editor.add_shape(ShapeKind::Ellipse, pos2(x, 100.0)));
        editor.select(ids);
        harness.run_steps(40);
        harness.state_mut().editor_mut().start_move(Pos2::ZERO);
        for index in 1..=6_u8 {
            let place = pos2(f32::from(index) * step, 0.0);
            harness.state_mut().editor_mut().drag_to(place, true, false);
            harness.run_steps(1);
        }
        let apart = seen(&harness, ids[1]).x - seen(&harness, ids[0]).x;
        for id in ids {
            let moment = harness.state().editor().stage.moment(id);
            assert!(matches!(moment, Some(Moment::Soft(..))), "{moment:?}");
        }
        apart / 300.0
    };
    let (slow, fast) = (lean(4.0), lean(40.0));
    assert!(slow > 1.0 && fast > slow + 0.05, "{slow} and {fast}");
}

#[test]
fn one_alone_is_as_before() {
    let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_editor();
    let editor = harness.state_mut().editor_mut();
    let id = editor.add_shape(ShapeKind::Ellipse, pos2(0.0, 0.0));
    harness.run_steps(40);
    let editor = harness.state_mut().editor_mut();
    editor.start_move(Pos2::ZERO);
    editor.drag_to(pos2(60.0, 0.0), true, false);
    harness.run_steps(1);
    let far = seen(&harness, id) - rest(&harness, id);
    assert!(far.length() < 0.1);
}
