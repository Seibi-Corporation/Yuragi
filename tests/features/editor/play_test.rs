//! The diagram while it is used, with the mouse and with the keyboard.

use egui::Key;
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
