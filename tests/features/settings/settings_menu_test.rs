use egui::Key;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;

use crate::helpers::Scene;

#[test]
fn it_opens_and_leaves_with_escape_or_with_the_keyboard() {
    let texts = AppLanguage::English.texts();
    for keys in [vec![Key::Escape], vec![Key::Tab; 9]] {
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
fn it_stays_open_after_a_choice() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_settings();
    harness.get_by_label(texts.settings_theme_dark).click();
    harness.run();
    assert!(harness.query_by_label(texts.settings_theme_light).is_some());
}
