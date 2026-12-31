//! The diagram while it is used, with the mouse and with the keyboard.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::Shape;

use crate::helpers::{AppHarness, Scene};

fn level(harness: &AppHarness, text: &str) -> f32 {
    let player = harness.state().editor().player().unwrap();
    player.diagram().shapes().iter().find(|shape| shape.text == text).unwrap().level
}

#[test]
fn a_click_on_the_switch_lights_the_lamp() {
    let mut harness = Scene::default().open_test();
    assert_eq!(level(&harness, "Kitchen"), 0.0);
    harness.get_by_label("Switch: Light").click();
    harness.run();
    assert_eq!(level(&harness, "Kitchen"), Shape::FULL);
}

#[test]
fn the_keyboard_uses_everything() {
    let mut harness = Scene::default().open_test();
    harness.get_by_label("Switch: Light").focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(level(&harness, "Kitchen"), Shape::FULL);
    harness.get_by_label("Slider: Speed").focus();
    harness.run();
    for key in [Key::ArrowRight, Key::ArrowRight, Key::ArrowLeft] {
        harness.key_press(key);
        harness.run();
    }
    assert_eq!(level(&harness, "Motor"), 5.0);
}

#[test]
fn a_slider_goes_where_it_is_pressed() {
    let mut harness = Scene::default().open_test();
    harness.get_by_label("Slider: Speed").click();
    harness.run();
    assert!((level(&harness, "Motor") - 50.0).abs() < 1.0);
}

#[test]
fn escape_f5_and_the_button_go_back_to_drawing() {
    let texts = AppLanguage::English.texts();
    for key in [Some(Key::Escape), Some(Key::F5), None] {
        let mut harness = Scene::default().open_test();
        let before = harness.state().editor().diagram().clone();
        harness.get_by_label("Switch: Light").click();
        harness.run();
        match key {
            Some(key) => harness.key_press(key),
            None => harness.get_by_label(texts.editor_stop).click(),
        }
        harness.run();
        assert!(harness.state().editor().player().is_none(), "{key:?}");
        assert_eq!(harness.state().editor().diagram(), &before);
    }
}

#[test]
fn an_action_is_added_and_changed_from_its_panel() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene { size: egui::vec2(1440.0, 1200.0), ..Scene::default() }.open_circuit();
    harness.get_by_label(texts.editor_action_add).click();
    harness.run();
    assert_eq!(harness.state().editor().diagram().rules().len(), 2);
    harness.get_all_by_label(texts.editor_action_remove).next().unwrap().click();
    harness.run();
    assert_eq!(harness.state().editor().diagram().rules().len(), 1);
    harness.get_by_role_and_label(Role::ComboBox, texts.editor_does).click();
    harness.run();
    harness.get_by_role_and_label(Role::RadioButton, texts.editor_turn_on).click();
    harness.run();
    let then = harness.state().editor().diagram().rules()[0].then;
    assert_eq!(then, yuragi::features::editor::Effect::TurnOn);
}
