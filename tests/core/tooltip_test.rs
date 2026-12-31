//! WCAG 1.4.13: what a control says of itself comes with the pointer and with the
//! keyboard, stays, and goes away with Escape.

use egui::{Key, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;

use crate::helpers::{AppHarness, Scene};

fn says(harness: &AppHarness, words: &str) -> bool {
    // The name of the button itself is always there; the tooltip is another.
    let words = words.to_owned();
    harness
        .query_all_by(move |node| {
            let value = node.value().unwrap_or_default();
            let label = node.label().unwrap_or_default();
            value.contains(&words) || label.contains(&words)
        })
        .count()
        > 1
}

#[test]
fn it_comes_with_the_keyboard_and_goes_with_escape() {
    let undo = AppLanguage::English.texts().editor_new;
    let mut harness = Scene::default().open_editor();
    harness.get_by_label(undo).focus();
    harness.run_steps(3);
    assert!(!says(&harness, undo), "not at once: it would be in the way");
    harness.run_steps(24);
    assert!(says(&harness, undo));
    harness.key_press(Key::Escape);
    harness.run_steps(3);
    assert!(!says(&harness, undo));
    assert!(harness.get_by_label(undo).is_focused(), "the keyboard stays there");
}

#[test]
fn it_comes_with_the_pointer_too() {
    let new = AppLanguage::English.texts().editor_new;
    let mut harness = Scene::default().open_editor();
    let place = harness.get_by_label(new).rect().center();
    harness.hover_at(place);
    harness.run_steps(40);
    assert!(says(&harness, new));
    harness.hover_at(pos2(500.0, 400.0));
    harness.run_steps(20);
    assert!(!says(&harness, new));
}
