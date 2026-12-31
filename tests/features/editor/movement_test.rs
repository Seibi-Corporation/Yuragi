//! What bends while it is carried, and what splits, as a person asks for them.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use yuragi::features::editor::{EditorState, Gesture, Moment, ObjectId};
use yuragi::features::settings::Motion;

use crate::helpers::{AppHarness, Scene};

fn editor(harness: &AppHarness) -> &EditorState {
    harness.state().editor()
}

fn button(harness: &mut AppHarness, pos: Pos2, pressed: bool) {
    let modifiers = Modifiers::COMMAND;
    harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers });
    harness.step();
}

fn key(harness: &mut AppHarness, key: Key, pressed: bool, repeat: bool) {
    let modifiers = Modifiers::COMMAND;
    harness.event(Event::ModifiersChanged(modifiers));
    harness.event(Event::Key { key, physical_key: None, pressed, repeat, modifiers });
    harness.step();
}

fn first(harness: &AppHarness) -> (ObjectId, Pos2) {
    let shape = &editor(harness).diagram().shapes()[0];
    (shape.id, editor(harness).camera.to_screen(shape.frame.center()))
}

/// Holds Ctrl and A, and pulls the first shape.
fn pull(harness: &mut AppHarness, by: egui::Vec2) -> ObjectId {
    let (id, place) = first(harness);
    key(harness, Key::A, true, false);
    harness.hover_at(place);
    harness.step();
    button(harness, place, true);
    for part in [0.4, 0.8, 1.0] {
        harness.hover_at(place + by * part);
        harness.step();
        key(harness, Key::A, true, true);
    }
    id
}

fn moving() -> Scene {
    Scene { motion: Motion::Full, ..Scene::default() }
}

#[test]
fn ctrl_a_and_a_drag_carry_the_shape_and_it_trembles_when_it_lands() {
    let mut harness = moving().open_sample();
    let before = editor(&harness).diagram().shapes()[0].frame;
    let by = vec2(80.0, 240.0);
    let id = pull(&mut harness, by);
    assert!(matches!(editor(&harness).gesture(), Some(Gesture::Stretch { .. })));
    let now = editor(&harness).diagram().shapes()[0].frame;
    assert!((now.min - before.min - by).length() < 1.0, "it goes with the pointer: {now:?}");
    harness.step();
    let Some(Moment::Soft(body, _)) = editor(&harness).stage.moment(id) else { panic!("not soft") };
    assert!(!body.is_still());
    let place = first(&harness).1;
    button(&mut harness, place, false);
    harness.step();
    let after = editor(&harness).diagram().shape(id).unwrap().frame;
    assert!((after.min - before.min - by).length() < 8.0, "{after:?}");
    assert!(matches!(editor(&harness).stage.moment(id), Some(Moment::Soft(..))));
    key(&mut harness, Key::A, false, false);
    assert_eq!(editor(&harness).selection().ids(), [id], "it did not select everything too");
    harness.run_steps(90);
    assert!(editor(&harness).stage.is_empty(), "it comes to rest");
    harness.state_mut().editor_mut().undo();
    assert_eq!(editor(&harness).diagram().shape(id).unwrap().frame, before);
}

#[test]
fn ctrl_a_alone_still_selects_everything() {
    let mut harness = Scene::default().open_sample();
    key(&mut harness, Key::A, true, false);
    assert!(editor(&harness).selection().is_empty(), "it waits for the drag");
    key(&mut harness, Key::A, false, false);
    assert_eq!(editor(&harness).selection().ids().len(), 4);
}

#[test]
fn ctrl_d_and_a_click_split_a_copy_off() {
    let mut harness = moving().open_sample();
    let (_, place) = first(&harness);
    key(&mut harness, Key::D, true, false);
    harness.hover_at(place);
    harness.step();
    button(&mut harness, place, true);
    button(&mut harness, place, false);
    harness.step();
    let copy = editor(&harness).selection().single().unwrap();
    assert_eq!(editor(&harness).diagram().shapes().len(), 5);
    assert!(matches!(editor(&harness).stage.moment(copy), Some(Moment::Split { .. })));
    let shapes = editor(&harness).diagram().shapes();
    let (copied, rest) = shapes.split_last().unwrap();
    assert!(rest.iter().all(|shape| !shape.frame.intersects(copied.frame)), "in a free place");
    key(&mut harness, Key::D, false, false);
    assert_eq!(editor(&harness).diagram().shapes().len(), 5, "only one copy");
}

#[test]
fn with_less_motion_the_result_is_the_same_and_nothing_moves() {
    let mut harness = Scene::default().open_sample();
    let id = pull(&mut harness, vec2(80.0, 240.0));
    let place = first(&harness).1;
    button(&mut harness, place, false);
    harness.step();
    assert!(editor(&harness).stage.is_empty());
    assert!(editor(&harness).diagram().shape(id).unwrap().frame.top() > 200.0);
}
