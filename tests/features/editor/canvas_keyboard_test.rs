//! Everything the canvas does, without a mouse.

use egui::{Event, Key, Modifiers, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::features::editor::{EditorState, ShapeKind};

use crate::helpers::{AppHarness, Scene};

fn editor(harness: &AppHarness) -> &EditorState {
    harness.state().editor()
}

fn press(harness: &mut AppHarness, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run();
}

#[test]
fn a_shape_from_the_panel_lands_in_view_and_selected() {
    let mut harness = Scene::default().open_editor();
    harness.get_by_label("Diamond").focus();
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    let shape = editor(&harness).single_shape().unwrap();
    assert_eq!(shape.kind, ShapeKind::Diamond);
    let camera = editor(&harness).camera;
    assert!(camera.view().contains_rect(camera.rect_to_screen(shape.frame)));
}

#[test]
fn enter_selects_a_shape_and_enter_again_writes_in_it() {
    let mut harness = Scene::default().open_sample();
    harness.get_by_label("Ellipse: Lamp").focus();
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(editor(&harness).single_shape().unwrap().text, "Lamp");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    harness.event(Event::Text(" 2".into()));
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(editor(&harness).single_shape().unwrap().text, "Lamp 2");
    assert!(editor(&harness).draft().is_none());
}

#[test]
fn typing_writes_in_the_selected_shape() {
    let mut harness = Scene::default().open_selected();
    for letter in ["H", "i"] {
        harness.event(Event::Text(letter.into()));
        harness.run();
    }
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(editor(&harness).single_shape().unwrap().text, "Hi");
}

#[test]
fn no_letter_is_lost_when_typing_fast() {
    let mut harness = Scene::default().open_selected();
    for letter in "Trabajo".chars() {
        harness.event(Event::Text(letter.into()));
        harness.step();
    }
    press(&mut harness, Modifiers::NONE, Key::Enter);
    assert_eq!(editor(&harness).single_shape().unwrap().text, "Trabajo");
}

#[test]
fn escape_leaves_the_text_and_then_the_selection() {
    let mut harness = Scene::default().open_selected();
    harness.event(Event::Text("X".into()));
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert_eq!(editor(&harness).single_shape().unwrap().text, "Switch");
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(editor(&harness).selection().is_empty());
}

#[test]
fn arrows_move_the_shape_and_not_the_focus() {
    let mut harness = Scene::default().open_sample();
    harness.get_by_label("Rounded: Switch").focus();
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    let before = editor(&harness).single_shape().unwrap().frame;
    press(&mut harness, Modifiers::NONE, Key::ArrowRight);
    press(&mut harness, Modifiers::SHIFT, Key::ArrowDown);
    let after = editor(&harness).single_shape().unwrap().frame;
    assert_eq!(after.min - before.min, vec2(8.0, 1.0));
    assert!(harness.get_by_label("Rounded: Switch").is_focused());
}

#[test]
fn ctrl_and_an_arrow_add_a_connected_shape() {
    let mut harness = Scene::default().open_selected();
    press(&mut harness, Modifiers::COMMAND, Key::ArrowLeft);
    assert_eq!(editor(&harness).diagram().shapes().len(), 5);
    assert_eq!(editor(&harness).diagram().connectors().len(), 4);
}

#[test]
fn the_common_keys_do_what_people_expect() {
    let mut harness = Scene::default().open_sample();
    let count = |harness: &AppHarness| editor(harness).diagram().shapes().len();
    press(&mut harness, Modifiers::COMMAND, Key::A);
    assert_eq!(editor(&harness).selection().ids().len(), 4);
    press(&mut harness, Modifiers::COMMAND, Key::D);
    assert_eq!(count(&harness), 8);
    press(&mut harness, Modifiers::NONE, Key::Delete);
    assert_eq!(count(&harness), 4);
    press(&mut harness, Modifiers::COMMAND, Key::Z);
    assert_eq!(count(&harness), 8);
    press(&mut harness, Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    assert_eq!(count(&harness), 4);
    press(&mut harness, Modifiers::COMMAND, Key::Z);
    press(&mut harness, Modifiers::COMMAND, Key::Y);
    assert_eq!(count(&harness), 4);
}

#[test]
fn copy_cut_and_paste() {
    let mut harness = Scene::default().open_selected();
    let count = |harness: &AppHarness| editor(harness).diagram().shapes().len();
    harness.event(Event::Copy);
    harness.run();
    harness.event(Event::Paste("Switch".into()));
    harness.run();
    assert_eq!(count(&harness), 5);
    harness.event(Event::Cut);
    harness.run();
    assert_eq!(count(&harness), 4);
}

#[test]
fn zoom_keys_change_the_canvas_and_not_the_interface() {
    let mut harness = Scene::default().open_sample();
    press(&mut harness, Modifiers::COMMAND, Key::Plus);
    assert_eq!(editor(&harness).camera.zoom(), 1.25);
    assert_eq!(harness.ctx.zoom_factor(), 1.0);
    press(&mut harness, Modifiers::COMMAND, Key::Num0);
    assert_eq!(editor(&harness).camera.zoom(), 1.0);
}

#[test]
fn a_connector_can_be_reached_and_deleted() {
    let mut harness = Scene::default().open_sample();
    harness.get_by_label("Connector from Switch to Is it on?").focus();
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Enter);
    press(&mut harness, Modifiers::NONE, Key::Delete);
    assert_eq!(editor(&harness).diagram().connectors().len(), 2);
    assert_eq!(editor(&harness).diagram().shapes().len(), 4);
}
