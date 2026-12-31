use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;

use crate::helpers::Scene;

#[test]
fn it_says_which_button_was_pressed() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_gallery();
    harness.get_by_label(texts.gallery_animate).click();
    harness.run();
    assert!(harness.query_by_label(&texts.gallery_last_pressed(texts.gallery_animate)).is_some());
}

#[test]
fn it_opens_at_the_top_even_when_the_welcome_screen_was_scrolled() {
    let scene = Scene { size: egui::vec2(640.0, 480.0), ..Scene::default() };
    let harness = scene.open_gallery();
    assert!(harness.get_by_label(AppLanguage::English.texts().common_back).rect().top() >= 0.0);
}
