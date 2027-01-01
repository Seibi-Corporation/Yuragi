//! A document with several pages.

use egui::{Key, Modifiers, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::errors::Failure;
use yuragi::features::editor::{
    Diagram, DiagramFile, DiagramRepository as _, EditorState, FileDiagramRepository, ShapeKind,
};

use crate::helpers::Scene;

/// Three pages with one, two and three shapes, and the last one in use.
fn three() -> EditorState {
    let mut state = EditorState::default();
    for page in 0..3_u8 {
        if page > 0 {
            state.add_page();
        }
        for place in 0..=page {
            state.add_shape(ShapeKind::Rectangle, pos2(f32::from(place) * 300.0, 0.0));
        }
    }
    state
}

/// How many shapes each page has, and which one is in use.
fn told(diagram: &Diagram) -> (Vec<usize>, usize) {
    let contents = diagram.contents();
    (contents.iter().map(|(_, page)| page.shapes().len()).collect(), diagram.page())
}

#[test]
fn each_page_has_its_own_things() {
    let mut state = three();
    assert_eq!(told(state.diagram()), (vec![1, 2, 3], 2));
    state.turn_to(0);
    assert_eq!(state.diagram().shapes().len(), 1);
    assert!(state.selection().is_empty());
    state.turn_page(-1);
    assert_eq!(told(state.diagram()), (vec![1, 2, 3], 2));
    state.turn_page(1);
    assert_eq!(told(state.diagram()), (vec![1, 2, 3], 0));
    state.move_page(0, 2);
    assert_eq!(told(state.diagram()), (vec![2, 3, 1], 2));
    state.copy_page(0, "Other".into());
    assert_eq!(told(state.diagram()), (vec![2, 2, 3, 1], 1));
    state.remove_page(1);
    assert_eq!(told(state.diagram()), (vec![2, 3, 1], 1));
}

#[test]
fn the_last_page_cannot_go() {
    let mut state = EditorState::default();
    state.add_shape(ShapeKind::Ellipse, pos2(0.0, 0.0));
    state.remove_page(0);
    assert_eq!(told(state.diagram()), (vec![1], 0));
}

#[test]
fn undoing_goes_to_the_page_where_it_was_done() {
    let mut state = three();
    state.turn_to(0);
    state.add_shape(ShapeKind::Ellipse, pos2(600.0, 0.0));
    state.turn_to(2);
    state.add_shape(ShapeKind::Ellipse, pos2(900.0, 0.0));
    assert_eq!(told(state.diagram()), (vec![2, 2, 4], 2));
    state.undo();
    assert_eq!(told(state.diagram()), (vec![2, 2, 3], 2));
    state.undo();
    assert_eq!(told(state.diagram()), (vec![1, 2, 3], 0));
    state.redo();
    state.redo();
    assert_eq!(told(state.diagram()), (vec![2, 2, 4], 2));
    // A page that was taken out comes back whole.
    state.remove_page(2);
    state.undo();
    assert_eq!(told(state.diagram()), (vec![2, 2, 4], 2));
}

#[test]
fn a_file_keeps_every_page_and_an_old_app_opens_only_one() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("book.yuragi");
    let files = FileDiagramRepository::new(None);
    let mut state = three();
    state.name_page(1, "  Detail ");
    files.save(&path, state.diagram()).unwrap();
    let back = files.open(&path).unwrap();
    assert_eq!(told(&back), (vec![1, 2, 3], 2));
    assert_eq!(back.pages()[1].name, "Detail");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\"version\": 7"));
    let alone = serde_json::to_string(&DiagramFile::from_diagram(&back.alone())).unwrap();
    assert!(alone.contains("\"version\":6") && !alone.contains("pages"));
    // A file whose pages say nothing right.
    let wrong = text.replace("\"page\": 2", "\"page\": 9");
    std::fs::write(&path, wrong).unwrap();
    assert_eq!(files.open(&path).map(|_| ()), Err(Failure::Unreadable));
}

#[test]
fn looking_at_another_page_is_not_a_change() {
    let mut state = three();
    let saved = state.diagram().clone();
    state.turn_to(1);
    assert!(state.diagram().is_same_document(&saved));
    state.add_shape(ShapeKind::Ellipse, pos2(600.0, 0.0));
    assert!(!state.diagram().is_same_document(&saved));
    state.undo();
    state.name_page(0, "First");
    assert!(!state.diagram().is_same_document(&saved));
}

#[test]
fn what_is_copied_goes_to_another_page() {
    let mut state = three();
    state.select_all();
    state.copy_selection();
    state.turn_to(0);
    state.paste();
    assert_eq!(told(state.diagram()), (vec![4, 2, 3], 0));
    // A widget that is kept takes no pages with it.
    state.select_all();
    assert_eq!(state.selection_content().pages().len(), 1);
}

#[test]
fn a_page_remembers_where_it_was_seen() {
    let mut harness = Scene::default().open_pages();
    let editor = harness.state_mut().editor_mut();
    editor.camera.pan(egui::vec2(-90.0, -40.0));
    let seen = editor.camera.center();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::PageDown);
    harness.run();
    assert_eq!(harness.state().editor().diagram().page(), 1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::PageUp);
    harness.run();
    let now = harness.state().editor().camera.center();
    assert!(now.distance(seen) < 1.0, "{now:?} {seen:?}");
}

#[test]
fn pages_are_made_and_named_without_a_mouse() {
    let mut harness = Scene::default().open_editor();
    for label in ["Pages: Page 1, 1 in all", "New page"] {
        harness.get_by_label(label).focus();
        harness.key_press(Key::Enter);
        harness.run();
    }
    harness.get_by_label("Change its name").focus();
    harness.key_press(Key::Enter);
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    harness.input_mut().events.push(egui::Event::Text("Night".into()));
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    harness.key_press(Key::Escape);
    harness.run();
    // Its tab is under the canvas.
    harness.get_by_label("Night");
    harness.get_by_label("Page 1").click();
    harness.run();
    assert_eq!(harness.state().editor().diagram().page(), 0);
}
