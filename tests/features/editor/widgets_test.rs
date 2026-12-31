//! Save a widget and use it again, as a person does.

use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::EditorState;

use crate::helpers::{AppHarness, Scene};

fn editor(harness: &AppHarness) -> &EditorState {
    harness.state().editor()
}

fn press_label(harness: &mut AppHarness, label: &str) {
    harness.get_by_label(label).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
}

#[test]
fn what_is_selected_becomes_a_widget_and_comes_back_with_a_click() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_sample();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    press_label(&mut harness, texts.editor_widget_save);
    assert_eq!(harness.state().library().widgets()[0].name, "Switch", "its first words");
    assert!(harness.query_by_label(&texts.editor_widget_saved("Switch")).is_some());
    // The first one is the widget: the part with that name goes below.
    harness.get_all_by_label("Switch").next().unwrap().focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(editor(&harness).diagram().shapes().len(), 8);
    assert_eq!(editor(&harness).selection().ids().len(), 4);
}

#[test]
fn a_removed_widget_can_come_back() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_widgets();
    press_label(&mut harness, &texts.editor_widget_remove("Lamp circuit"));
    assert!(harness.state().library().widgets().is_empty());
    let undo = harness.get_all_by_label(texts.editor_undo).last().unwrap();
    undo.click();
    harness.run();
    assert_eq!(harness.state().library().widgets().len(), 1);
}

#[test]
fn the_keys_group_and_ungroup() {
    let mut harness = Scene::default().open_widgets();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::G);
    harness.run();
    assert!(editor(&harness).can_ungroup());
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::G);
    harness.run();
    assert!(!editor(&harness).can_ungroup());
}
