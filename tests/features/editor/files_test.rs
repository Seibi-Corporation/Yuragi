//! Files, backgrounds and the window, as a person uses them.

use egui::{Key, Modifiers, ViewportCommand};
use egui_kittest::kittest::Queryable as _;
use yuragi::app::AppScreen;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiBackdrop;
use yuragi::features::editor::{Diagram, Pattern, WorkDraft};

use crate::helpers::fake_files::FakeFiles;
use crate::helpers::{AppHarness, Scene};

fn press(harness: &mut AppHarness, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run();
}

fn commands(harness: &AppHarness) -> Vec<ViewportCommand> {
    let outputs = harness.output().viewport_output.values();
    outputs.flat_map(|output| output.commands.clone()).collect()
}

#[test]
fn the_question_starts_on_save_and_escape_leaves_it() {
    let mut harness = Scene::default().open_question();
    let texts = AppLanguage::English.texts();
    assert!(harness.query_by_label(texts.editor_question_title).is_some());
    let mut buttons = harness.query_all_by_label(texts.editor_save);
    assert!(buttons.any(|button| button.is_focused()));
    drop(buttons);
    press(&mut harness, Modifiers::NONE, Key::Escape);
    assert!(harness.query_by_label(texts.editor_question_title).is_none());
    assert_eq!(harness.state().editor().diagram().shapes().len(), 4);
}

#[test]
fn the_keys_of_the_canvas_rest_behind_the_question() {
    let mut harness = Scene::default().open_question();
    press(&mut harness, Modifiers::COMMAND, Key::A);
    press(&mut harness, Modifiers::NONE, Key::Delete);
    assert_eq!(harness.state().editor().diagram().shapes().len(), 4);
}

#[test]
fn not_saving_starts_a_new_diagram() {
    let mut harness = Scene::default().open_question();
    harness.get_by_label(AppLanguage::English.texts().editor_discard).click();
    harness.run();
    assert_eq!(harness.state().editor().diagram(), &Diagram::default());
}

#[test]
fn a_diagram_opens_from_the_start_screen() {
    let files = FakeFiles::default();
    let sample = Scene::default().open_sample().state().editor().diagram().clone();
    files.files.borrow_mut().insert("Lamp.yuragi".into(), sample.clone());
    files.will_choose_file("Lamp.yuragi");
    let mut harness = Scene::default().open_files(files);
    harness.get_by_label(AppLanguage::English.texts().welcome_open).click();
    harness.run();
    assert_eq!(harness.state().screen(), AppScreen::Editor);
    assert_eq!(harness.state().editor().diagram(), &sample);
    assert!(harness.query_all_by_label("Lamp").count() > 1, "the name shows, besides the part");
}

#[test]
fn after_a_surprise_close_the_app_starts_with_the_work() {
    let files = FakeFiles::default();
    let sample = Scene::default().open_sample().state().editor().diagram().clone();
    *files.draft.borrow_mut() = Some(WorkDraft { diagram: sample, path: None });
    let mut harness = Scene::default().open_files(files);
    let camera = harness.state().editor().camera;
    let drawn = harness.state().editor().diagram().bounds().unwrap();
    assert!(camera.view().contains_rect(camera.rect_to_screen(drawn)), "it is in view");
    assert!(camera.view().height() > 400.0, "the notice leaves room for the canvas");
    assert_eq!(harness.state().screen(), AppScreen::Editor);
    let texts = AppLanguage::English.texts();
    assert!(harness.query_by_label(texts.editor_recovered).is_some());
    harness.get_by_label(texts.common_close).click();
    harness.run();
    assert!(harness.query_by_label(texts.editor_recovered).is_none());
}

#[test]
fn the_background_changes_and_can_be_undone() {
    let mut harness = Scene::default().open_background();
    let texts = AppLanguage::English.texts();
    harness.get_by_label(texts.editor_blue).click();
    harness.run();
    harness.get_by_label(texts.editor_lines).click();
    harness.run();
    let background = harness.state().editor().diagram().background;
    assert_eq!((background.color, background.pattern), (YuragiBackdrop::Blue, Pattern::Lines));
    harness.state_mut().editor_mut().undo();
    assert_eq!(harness.state().editor().diagram().background.pattern, Pattern::Dots);
}

#[test]
fn f11_asks_for_the_whole_screen() {
    let mut harness = Scene::default().open_editor();
    harness.key_down(Key::F11);
    harness.step();
    let all = commands(&harness);
    assert!(all.contains(&ViewportCommand::Fullscreen(true)), "{all:?}");
}
