//! The table where a widget is drawn part by part.

use egui::{Key, Modifiers, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::app::AppScreen;
use yuragi::core::l10n::{AppLanguage, YuragiTexts};
use yuragi::features::editor::{Library, ShapeKind};

use crate::helpers::fake_files::FakeFiles;
use crate::helpers::sample_library::{open_card, sample_library};
use crate::helpers::{AppHarness, Scene};

fn texts() -> &'static YuragiTexts {
    AppLanguage::English.texts()
}

fn press(harness: &mut AppHarness, label: &str) {
    harness.get_by_label(label).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
}

fn draw(harness: &mut AppHarness) {
    let state = &mut harness.state_mut().workshop_mut().unwrap().state;
    state.add_shape(ShapeKind::Diamond, pos2(500.0, 200.0));
    harness.run();
}

#[test]
fn a_widget_is_drawn_again_and_the_diagram_waits() {
    let (mut harness, stored) =
        Scene::default().open_library_with(FakeFiles::default(), sample_library());
    open_card(&mut harness, "Foco con");
    press(&mut harness, texts().library_edit);
    assert_eq!(harness.state().screen(), AppScreen::Workshop);
    draw(&mut harness);
    press(&mut harness, texts().library_save);
    assert_eq!(harness.state().screen(), AppScreen::Library);
    assert_eq!(stored.stored.borrow().widgets[1].content.shapes().len(), 3);
    assert_eq!(harness.state().editor().diagram().shapes().len(), 0);
}

#[test]
fn a_new_widget_opens_its_card_to_get_a_name() {
    let (mut harness, stored) =
        Scene::default().open_library_with(FakeFiles::default(), Library::default());
    press(&mut harness, texts().library_new);
    draw(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run();
    assert_eq!(stored.stored.borrow().widgets.len(), 1);
    assert_eq!(harness.state().library_page().opened().unwrap().name, texts().library_new);
}

#[test]
fn leaving_with_changes_asks_first() {
    let mut harness = Scene::default().open_workshop();
    press(&mut harness, texts().common_back);
    assert_eq!(harness.state().screen(), AppScreen::Library, "nothing changed");
    open_card(&mut harness, "Tablero");
    press(&mut harness, texts().library_edit);
    draw(&mut harness);
    press(&mut harness, texts().common_back);
    assert!(harness.query_by_label(texts().library_question).is_some());
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(harness.state().screen(), AppScreen::Workshop);
    press(&mut harness, texts().common_back);
    press(&mut harness, texts().editor_discard);
    assert_eq!(harness.state().library().widgets(), sample_library().widgets);
}

#[test]
fn a_file_that_is_opened_does_not_lose_the_widget() {
    let mut harness = Scene::default().open_workshop();
    draw(&mut harness);
    let ctx = harness.ctx.clone();
    harness.state_mut().open_file(&ctx, "a.yuragi".into());
    harness.run();
    assert_eq!(harness.state().screen(), AppScreen::Workshop);
    assert!(harness.query_by_label(texts().library_question).is_some());
}

#[test]
fn a_part_is_found_by_its_name() {
    let mut harness = Scene::default().open_workshop();
    let state = &mut harness.state_mut().workshop_mut().unwrap().state;
    let id = state.diagram().shapes()[2].id;
    state.set_name(id, "perilla");
    harness.run();
    // One on the canvas and one in the list.
    let name = texts().editor_named(texts().editor_slider, "perilla");
    let row = harness
        .get_all_by_label(&name)
        .max_by(|one, two| one.rect().left().total_cmp(&two.rect().left()));
    row.unwrap().click();
    harness.run();
    let state = &harness.state().workshop().unwrap().state;
    assert_eq!(state.selection().single(), Some(id));
}
