//! The list of languages, with its flags and its field.

use egui::{Event, Key};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use yuragi::core::l10n::AppLanguage;

use crate::helpers::{AppHarness, Scene, open_menu};

fn open() -> AppHarness {
    let mut harness = Scene::default().open();
    let texts = AppLanguage::English.texts();
    open_menu(&mut harness, &texts.settings_language_now("English"));
    harness
}

fn write(harness: &mut AppHarness, words: &str) {
    harness.event(Event::Text(words.to_owned()));
    harness.run();
}

#[test]
fn all_of_them_are_there_with_their_own_name() {
    let harness = open();
    for language in AppLanguage::ALL {
        assert!(harness.query_by_label(language.own_name()).is_some(), "{language:?}");
    }
}

#[test]
fn it_is_found_by_any_of_its_names_without_the_mouse() {
    for words in ["portu", "Portuguese", "português", "pt"] {
        let mut harness = open();
        write(&mut harness, words);
        assert!(harness.query_by_label(AppLanguage::Spanish.own_name()).is_none(), "{words}");
        harness.key_press(Key::Enter);
        harness.run();
        assert_eq!(harness.state().settings().language(), AppLanguage::Portuguese, "{words}");
        assert!(harness.query_by_label("Iniciar").is_none(), "the list is closed");
    }
}

#[test]
fn it_says_when_there_is_none() {
    let mut harness = open();
    write(&mut harness, "klingon");
    let texts = AppLanguage::English.texts();
    assert!(harness.query_by_label(texts.settings_language_none).is_some());
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(harness.state().settings().language(), AppLanguage::English);
}

#[test]
fn the_one_in_use_is_the_first() {
    let harness = open();
    let top = |one: AppLanguage| harness.get_by_label(one.own_name()).rect().top();
    for other in AppLanguage::ALL.into_iter().filter(|one| *one != AppLanguage::English) {
        assert!(top(AppLanguage::English) < top(other), "{other:?}");
    }
}

#[test]
fn each_one_says_its_name_in_the_language_in_use() {
    for now in [AppLanguage::Spanish, AppLanguage::English] {
        let texts = now.texts();
        let mut harness = Scene { language: now, ..Scene::default() }.open();
        open_menu(&mut harness, &texts.settings_language_now(now.own_name()));
        for language in AppLanguage::ALL {
            let row = harness.get_by_label(language.own_name());
            let said = row.accesskit_node().description().unwrap_or_default();
            assert!(language.name_in(texts).starts_with(&said), "{language:?}");
            assert!(!said.is_empty() && !said.contains(','), "{said}");
        }
    }
}
