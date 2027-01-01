//! From one page to another while the diagram is used.

use egui::accesskit::Role;
use egui::{Key, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    DiagramFile, DiagramRepository as _, EditorState, FileDiagramRepository, ObjectId, PageWay,
    ShapeKind,
};
use yuragi::features::settings::Motion;

use crate::helpers::Scene;

/// Three pages with a figure each, and the first one in use.
fn three() -> (EditorState, Vec<ObjectId>) {
    let mut state = EditorState::default();
    let mut ids = Vec::new();
    for page in 0..3_u8 {
        if page > 0 {
            state.add_page();
        }
        ids.push(state.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0)));
    }
    state.turn_to(0);
    (state, ids)
}

fn press(state: &mut EditorState, id: ObjectId) {
    state.player_mut().unwrap().press(id);
    state.follow_cues();
}

#[test]
fn a_figure_takes_to_another_page_and_the_test_goes_on_there() {
    let (mut state, ids) = three();
    let last = state.diagram().pages()[2].id;
    state.set_link(ids[0], Some(PageWay::To(last)));
    state.turn_to(2);
    state.set_link(ids[2], Some(PageWay::Before));
    state.turn_to(0);
    let before = state.diagram().clone();
    state.start_test();
    press(&mut state, ids[0]);
    assert_eq!(state.diagram().page(), 2);
    assert!(state.player().is_some());
    press(&mut state, ids[2]);
    assert_eq!(state.diagram().page(), 1);
    // The next page has nothing that answers.
    press(&mut state, ids[1]);
    assert_eq!(state.diagram().page(), 1);
    state.stop_test();
    assert_eq!(state.diagram(), &before, "back to where it was drawn");
}

#[test]
fn after_the_last_page_there_is_nowhere_to_go() {
    let (mut state, ids) = three();
    state.set_link(ids[0], Some(PageWay::Before));
    state.start_test();
    press(&mut state, ids[0]);
    assert_eq!(state.diagram().page(), 0);
    assert!(state.turn_in_use(PageWay::Next));
    assert!(state.turn_in_use(PageWay::Next));
    assert!(!state.turn_in_use(PageWay::Next));
}

#[test]
fn a_link_knows_its_page_wherever_it_is_moved_and_after_a_file() {
    let folder = tempfile::tempdir().unwrap();
    let files = FileDiagramRepository::new(Some(folder.path().join("draft")));
    let path = folder.path().join("links.yuragi");
    let (mut state, ids) = three();
    state.name_page(2, "Map");
    let map = state.diagram().pages()[2].id;
    state.set_link(ids[0], Some(PageWay::To(map)));
    state.move_page(2, 1);
    files.save(&path, state.diagram()).unwrap();
    let mut state = EditorState::default();
    state.replace(files.open(&path).unwrap());
    state.start_test();
    press(&mut state, ids[0]);
    assert_eq!(state.diagram().pages()[state.diagram().page()].name, "Map");
    state.stop_test();
    // Its page goes away: it does nothing, and it still says so.
    state.remove_page(1);
    state.turn_to(0);
    assert_eq!(state.link_of(ids[0]), Some(PageWay::To(map)));
    assert_eq!(state.diagram().page_of(PageWay::To(map)), None);
}

#[test]
fn only_a_document_with_links_asks_for_a_new_app() {
    let (mut state, ids) = three();
    let version = |state: &EditorState| {
        serde_json::to_value(DiagramFile::from_diagram(state.diagram())).unwrap()["version"].clone()
    };
    assert_eq!(version(&state), 7);
    state.set_link(ids[0], Some(PageWay::Next));
    assert_eq!(version(&state), 8);
    state.set_link(ids[0], None);
    assert_eq!(version(&state), 7);
}

#[test]
fn what_is_presented_goes_on_with_the_next_page() {
    let (mut state, _) = three();
    state.start_show(false);
    state.reel.time = state.diagram().film().seconds;
    state.go_next();
    assert_eq!(state.diagram().page(), 1);
    assert!(state.show().is_some() && state.reel.is_playing);
    state.go_back();
    assert_eq!(state.diagram().page(), 0);
    state.go_next();
    state.stop_show();
    assert_eq!(state.diagram().page(), 0);
}

#[test]
fn the_page_goes_out_while_the_other_comes_in() {
    let scene = Scene { motion: Motion::Full, ..Scene::default() };
    let mut harness = scene.open_sample();
    let editor = harness.state_mut().editor_mut();
    editor.add_page();
    editor.turn_to(0);
    editor.start_test();
    harness.run_steps(3);
    let editor = harness.state_mut().editor_mut();
    assert!(editor.turn_in_use(PageWay::Next));
    let mut last = 1.0;
    for _ in 0..10 {
        harness.step();
        let Some(turn) = harness.state().editor().page_turn() else { break };
        let [was, now] = turn.places();
        assert!((now - was - 1.0).abs() < 0.001, "one beside the other");
        assert!(now <= last);
        last = now;
    }
    assert!(last < 0.9, "it moves");
    harness.run_steps(20);
    assert!(harness.state().editor().page_turn().is_none());
}

#[test]
fn a_link_is_made_from_the_panel_with_the_keyboard() {
    let scene = Scene { language: AppLanguage::Spanish, ..Scene::default() };
    let mut harness = scene.open_selected();
    let editor = harness.state_mut().editor_mut();
    let id = editor.selection().ids()[0];
    assert!(editor.link_of(id).is_none());
    editor.add_page();
    editor.turn_to(0);
    editor.select([id]);
    harness.run();
    let field = harness.get_by_role_and_label(Role::ComboBox, "Al presionarla, ir a");
    field.scroll_to_me();
    field.focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    harness.get_by_label("la siguiente").click();
    harness.run();
    assert_eq!(harness.state().editor().link_of(id), Some(PageWay::Next));
}
