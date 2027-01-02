//! What the checker finds, and what it puts right.

use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiTheme;
use yuragi::features::editor::{EditorState, FindingKind, Review};

use crate::helpers::Scene;
use crate::helpers::lane_scenes::draw_lanes;
use crate::helpers::review_scenes::{add, box_at, draw_fine, draw_wrong};

/// Without the letters of the window: each word is as wide as in a book.
fn kinds(state: &EditorState) -> Vec<FindingKind> {
    let height = |shape: &yuragi::features::editor::Shape| {
        let rows = (shape.text.chars().count() as f32 * 8.0 / shape.frame.width()).ceil();
        rows * 18.0
    };
    let found = Review::of(state.diagram(), YuragiTheme::Light, height);
    found.iter().map(|one| one.kind).collect()
}

#[test]
fn what_is_fine_says_nothing() {
    let mut state = EditorState::default();
    assert!(kinds(&state).is_empty());
    draw_fine(&mut state);
    assert!(kinds(&state).is_empty(), "{:?}", kinds(&state));
    // What is over a lane is there on purpose.
    let mut state = EditorState::default();
    draw_lanes(&mut state);
    assert!(kinds(&state).is_empty(), "{:?}", kinds(&state));
}

#[test]
fn one_of_each_is_found() {
    let mut state = EditorState::default();
    draw_wrong(&mut state);
    let found = kinds(&state);
    for kind in [
        FindingKind::Cut,
        FindingKind::Hidden,
        FindingKind::Overlap,
        FindingKind::Faint,
        FindingKind::Loose,
        FindingKind::Empty,
        FindingKind::Lost,
    ] {
        assert!(found.contains(&kind), "{kind:?} in {found:?}");
    }
}

#[test]
fn a_group_is_as_the_person_wants() {
    let mut state = EditorState::default();
    let ids = [0.0, 60.0].map(|x| add(&mut state, "Uno", box_at(x, 0.0)));
    assert_eq!(kinds(&state), [FindingKind::Overlap]);
    state.select(ids);
    state.group_selection();
    assert!(kinds(&state).is_empty());
}

#[test]
fn what_can_be_fixed_is_fixed_in_one_step() {
    let mut harness = Scene::default().open_review();
    let texts = AppLanguage::English.texts();
    let before = harness.state().editor().diagram().clone();
    harness.get_by_label(texts.review_fix_all).click();
    harness.run();
    let editor = harness.state().editor();
    let left = &editor.reviewer.as_ref().unwrap().findings;
    assert!(!left.is_empty());
    assert!(left.iter().all(|one| !one.kind.has_fix()), "{left:?}");
    harness.state_mut().editor_mut().undo();
    assert_eq!(harness.state().editor().diagram(), &before);
}

#[test]
fn to_press_one_goes_there() {
    let mut harness = Scene::default().open_review();
    let finding = harness.state().editor().reviewer.as_ref().unwrap().findings[0].clone();
    let texts = AppLanguage::English.texts();
    harness.get_all_by_label_contains(texts.review_go).next().unwrap().click();
    harness.run();
    assert_eq!(harness.state().editor().selection().ids(), finding.ids);
    harness.key_press_modifiers(Modifiers::NONE, Key::F7);
    harness.run();
    assert!(harness.state().editor().reviewer.is_none());
}
