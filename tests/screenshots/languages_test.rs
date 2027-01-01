//! How each language looks, to see that its words fit:
//! `cargo test --test yuragi_tests pictures_of_languages -- --ignored`.

use std::fs;

use egui::vec2;
use yuragi::core::l10n::AppLanguage;

use crate::helpers::{Scene, open_menu};

#[test]
#[ignore = "it only makes pictures to look at"]
fn pictures_of_languages() {
    fs::create_dir_all("build/languages").unwrap();
    for language in AppLanguage::ALL {
        let scene = || Scene { language, size: vec2(1100.0, 760.0), ..Scene::default() };
        let mut list = scene().open();
        open_menu(&mut list, &language.texts().settings_language_now(language.own_name()));
        let all = [
            ("start", list),
            ("selected", scene().open_selected()),
            ("learn", scene().open_learn()),
        ];
        for (name, mut harness) in all {
            let path = format!("build/languages/{}_{name}.png", language.code());
            harness.render().unwrap().save(path).unwrap();
        }
    }
}
