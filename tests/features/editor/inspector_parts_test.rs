//! The sections of the panel of the selection.

use egui::Key;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{DeskState, InspectorPart};

use super::desk_test::FakeDesk;
use crate::helpers::{AppHarness, Scene};

fn is_open(harness: &AppHarness, name: &str) -> bool {
    let fold = harness.get_by_role_and_label(egui::accesskit::Role::Button, name);
    fold.accesskit_node().data().is_expanded().unwrap()
}

#[test]
fn only_what_is_used_the_most_comes_open() {
    let desk = DeskState::default();
    let open = InspectorPart::ALL.map(|part| desk.is_part_open(part));
    assert_eq!(open, [true, true, false, false]);
}

#[test]
fn they_stay_as_the_person_left_them() {
    let kept = FakeDesk::default();
    let mut desk = DeskState::load(Box::new(kept.clone()));
    desk.open_part(InspectorPart::Life, true);
    desk.open_part(InspectorPart::Look, false);
    let desk = DeskState::load(Box::new(kept));
    let open = InspectorPart::ALL.map(|part| desk.is_part_open(part));
    assert_eq!(open, [true, false, true, false]);
    assert!(!desk.is_usual(), "it can go back");
}

#[test]
fn the_keyboard_folds_a_section() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_selected();
    *harness.state_mut().desk_mut() = DeskState::default();
    harness.run();
    assert!(is_open(&harness, texts.desk_part_look));
    assert!(!is_open(&harness, texts.desk_part_life));
    assert!(harness.query_by_label(texts.editor_movement).is_none());
    harness.get_by_label(texts.desk_part_life).focus();
    harness.key_press(Key::Enter);
    harness.run();
    assert!(is_open(&harness, texts.desk_part_life));
    assert!(harness.query_by_label(texts.editor_movement).is_some());
}
