//! The finder of everything, and the menu of the right button.

use egui::{Key, Modifiers, PointerButton, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::{AppLanguage, YuragiSearch};
use yuragi::core::shortcuts::{YuragiAction, YuragiKeys};
use yuragi::features::editor::ShapeKind;

use crate::helpers::{AppHarness, Scene};

fn open() -> AppHarness {
    Scene { language: AppLanguage::Spanish, ..Scene::default() }.open_editor()
}

/// Opens it, writes and presses Enter, without the mouse.
fn find(harness: &mut AppHarness, words: &str) {
    harness.key_press_modifiers(Modifiers::COMMAND, Key::P);
    harness.run();
    harness.event(egui::Event::Text(words.to_owned()));
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
}

fn press(harness: &mut AppHarness, at: egui::Pos2, button: PointerButton) {
    harness.hover_at(at);
    harness.run();
    for pressed in [true, false] {
        let modifiers = Modifiers::NONE;
        harness.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers });
        harness.run();
    }
}

#[test]
fn what_begins_with_the_words_goes_first() {
    let rank = |text| YuragiSearch::rank(text, "pila");
    assert!(rank("Pila") < rank("Pila de llamadas"));
    assert!(rank("Pila de llamadas") < rank("Una pila"));
    assert!(rank("Una pila") < rank("Apilar"));
    assert_eq!(rank("Cola"), None);
    assert!(YuragiSearch::rank("Árbol binario", "arbol bin").is_some(), "without accents");
}

#[test]
fn the_keyboard_is_enough_to_add_a_figure() {
    let mut harness = open();
    find(&mut harness, "rombo");
    let shapes = harness.state().editor().diagram().shapes();
    assert_eq!(shapes.len(), 1);
    assert_eq!(shapes[0].kind, ShapeKind::Diamond);
    assert!(harness.state().editor().finder().is_none(), "it closes by itself");
}

#[test]
fn an_action_answers_as_with_its_keys() {
    let mut harness = open();
    // Without anything drawn there is nothing to duplicate.
    find(&mut harness, "duplicar");
    assert!(harness.state().editor().finder().is_some());
    harness.key_press(Key::Escape);
    harness.run();
    harness.state_mut().editor_mut().add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    harness.run();
    find(&mut harness, "duplicar");
    assert_eq!(harness.state().editor().diagram().shapes().len(), 2);
    find(&mut harness, "seleccionar todo");
    assert_eq!(harness.state().editor().selection().ids().len(), 2);
    find(&mut harness, "exportar");
    assert!(harness.state().editor().exporting.is_open);
}

#[test]
fn what_is_drawn_and_the_pages_are_found() {
    let mut harness = open();
    let editor = harness.state_mut().editor_mut();
    let id = editor.add_shape(ShapeKind::Rectangle, pos2(4000.0, 0.0));
    editor.start_text(id, Some("Bodega norte".to_owned()));
    editor.finish_text(20.0);
    editor.select([]);
    editor.add_page();
    editor.name_page(1, "Costos del mes");
    editor.turn_to(0);
    harness.run();
    find(&mut harness, "norte");
    assert!(harness.state().editor().selection().contains(id));
    let camera = &harness.state().editor().camera;
    assert!(camera.view().contains(camera.to_screen(pos2(4000.0, 0.0))), "it goes there");
    find(&mut harness, "costos");
    assert_eq!(harness.state().editor().diagram().page(), 1);
}

#[test]
fn it_remembers_what_was_used() {
    let mut harness = open();
    find(&mut harness, "rombo");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::P);
    harness.run();
    assert!(harness.query_by_label("Lo último que usaste").is_some());
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().editor().diagram().shapes().len(), 2);
}

#[test]
fn the_keys_are_read_as_they_are_on_the_keyboard() {
    let harness = open();
    let keys = YuragiKeys::now(&harness.ctx, YuragiAction::Front);
    assert_eq!(YuragiKeys::words(&harness.ctx, &keys), "Ctrl+]");
}

#[test]
fn it_says_when_nothing_has_that_name() {
    let mut harness = open();
    find(&mut harness, "xyzxyz");
    assert!(harness.query_by_label_contains("Nada se llama así").is_some());
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().editor().finder().is_none());
}

#[test]
fn the_right_button_opens_what_can_be_done() {
    let mut harness = open();
    let editor = harness.state_mut().editor_mut();
    let id = editor.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    editor.fit_all();
    editor.select([]);
    harness.run();
    let editor = harness.state().editor();
    let middle = editor.diagram().shape(id).unwrap().frame.center();
    let place = editor.camera.to_screen(middle);
    press(&mut harness, place, PointerButton::Secondary);
    assert!(harness.state().editor().selection().contains(id), "it is about that one");
    harness.get_by_label("Cortar").click();
    harness.run();
    let editor = harness.state().editor();
    assert!(editor.diagram().shapes().is_empty());
    assert!(editor.context_menu.is_none(), "it closes by itself");
    // On the canvas there are other things.
    let corner = editor.camera.view().left_top() + egui::vec2(40.0, 120.0);
    press(&mut harness, corner, PointerButton::Secondary);
    assert!(harness.query_by_label("Cortar").is_none());
    assert!(harness.query_by_label("Pegar").is_some());
}

#[test]
fn the_menu_opens_and_closes_with_the_keyboard() {
    let mut harness = open();
    let editor = harness.state_mut().editor_mut();
    let id = editor.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    harness.run();
    harness.key_press_modifiers(Modifiers::SHIFT, Key::F10);
    harness.run();
    assert!(harness.get_by_label("Cortar").is_focused(), "the keyboard goes to it");
    harness.key_press(Key::Escape);
    harness.run();
    let editor = harness.state().editor();
    assert!(editor.context_menu.is_none());
    assert!(editor.selection().contains(id), "Escape only closes the menu");
}

#[test]
fn the_window_grows_back_after_few_answers() {
    let mut harness = open();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::P);
    harness.run();
    harness.event(egui::Event::Text("postgres".to_owned()));
    harness.run();
    harness.state_mut().editor_mut().finder_mut().unwrap().words = "a".to_owned();
    harness.run();
    let rows = harness.query_all_by_role(egui::accesskit::Role::Button);
    let window = harness.ctx.content_rect();
    let inside = rows.filter(|row| window.contains_rect(row.rect())).count();
    assert!(inside > 20, "only {inside} are seen");
}
