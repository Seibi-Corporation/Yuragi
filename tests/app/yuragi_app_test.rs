use egui_kittest::kittest::Queryable as _;
use yuragi::app::AppScreen;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiTheme;

use crate::helpers::fake_settings::FakeSettings;
use crate::helpers::{Scene, open_menu};

#[test]
fn goes_to_the_gallery_and_back() {
    let mut harness = Scene::default().open_gallery();
    assert_eq!(harness.state().screen(), AppScreen::Gallery);
    harness.get_by_label(AppLanguage::English.texts().common_back).click();
    harness.run();
    assert_eq!(harness.state().screen(), AppScreen::Welcome);
}

#[test]
fn a_new_theme_and_language_show_at_once() {
    let mut harness = Scene::default().open();
    open_menu(&mut harness, AppLanguage::English.texts().settings_theme);
    harness.get_by_label("Dark").click();
    harness.run();
    assert_eq!(YuragiTheme::current(&harness.ctx), YuragiTheme::Dark);
    open_menu(&mut harness, &AppLanguage::English.texts().settings_language_now("English"));
    harness.get_by_label("Español").click();
    harness.run();
    assert!(harness.query_by_label(AppLanguage::Spanish.texts().welcome_title).is_some());
}

#[test]
fn says_when_a_choice_was_not_stored() {
    let broken = FakeSettings { broken: true, ..FakeSettings::default() };
    let mut harness = Scene::default().open_with(broken);
    let texts = harness.state().settings().language().texts();
    assert!(harness.query_by_label(texts.error_storage).is_none());
    open_menu(&mut harness, texts.settings_theme);
    harness.get_by_label(texts.settings_theme_dark).click();
    harness.run();
    assert!(harness.query_by_label(texts.error_storage).is_some());
}
