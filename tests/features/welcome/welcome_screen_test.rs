use egui_kittest::kittest::Queryable as _;
use yuragi::core::config::AppEnvironment;
use yuragi::core::l10n::AppLanguage;

use crate::helpers::Scene;

#[test]
fn the_gallery_is_only_for_who_builds_the_app() {
    let texts = AppLanguage::English.texts();
    let dev = Scene::default().open();
    assert!(dev.query_by_label(texts.welcome_open_gallery).is_some());
    let prod = Scene { environment: AppEnvironment::Prod, ..Scene::default() }.open();
    assert!(prod.query_by_label(texts.welcome_open_gallery).is_none());
}
