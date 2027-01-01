use egui::Key;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::Appearance;

use crate::helpers::{Scene, open_menu};

#[test]
fn it_opens_and_leaves_with_escape_or_with_the_keyboard() {
    let texts = AppLanguage::English.texts();
    for keys in [vec![Key::Escape], vec![Key::Tab; 5]] {
        let mut harness = Scene::default().open_settings();
        assert!(harness.query_by_label(texts.settings_theme_dark).is_some());
        for key in keys {
            harness.key_press(key);
            harness.run();
        }
        assert!(harness.query_by_label(texts.settings_theme_dark).is_none());
    }
}

#[test]
fn a_choice_counts_and_closes_the_list() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_settings();
    harness.get_by_label(texts.settings_theme_dark).click();
    harness.run();
    assert!(harness.query_by_label(texts.settings_theme_dark).is_none());
    assert_eq!(harness.state().settings().appearance(), Appearance::Dark);
}

#[test]
fn the_editor_has_everything_in_one_menu() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_editor();
    open_menu(&mut harness, texts.settings_open);
    assert!(harness.query_by_label(texts.settings_theme_dark).is_some());
    // The languages are folded: they are many.
    harness.get_by_label(&texts.settings_language_now("English")).click();
    harness.run();
    harness.get_by_label("Español").scroll_to_me();
    harness.run();
    harness.get_by_label("Español").click();
    harness.run();
    assert_eq!(harness.state().settings().language(), AppLanguage::Spanish);
}
