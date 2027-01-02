//! The same screens in every language, in the smallest window: where the words
//! are the longest, or are drawn with the fonts of the computer.
//! `cargo test --test yuragi_tests pictures_of_languages -- --ignored` makes
//! bigger pictures, only to look at.

use std::fs;

use egui::vec2;
use yuragi::core::l10n::AppLanguage;

use super::screens_test::{nothing_leaves_the_window, save};
use crate::helpers::{AppHarness, Scene, open_menu};

type Opens = (&'static str, fn(Scene) -> AppHarness);

const SCREENS: [Opens; 14] = [
    ("welcome", Scene::open),
    ("update", Scene::open_update),
    ("mandatory", Scene::open_mandatory_update),
    ("gallery", Scene::open_gallery),
    ("settings", Scene::open_settings),
    ("selected", Scene::open_selected),
    ("background", Scene::open_background),
    ("question", Scene::open_question),
    ("shortcuts", Scene::open_shortcuts),
    ("blocks", Scene::open_blocks),
    ("plan", Scene::open_plan),
    ("review", Scene::open_review),
    ("sounds", Scene::open_rhythm),
    ("times", Scene::open_times),
];

fn look(languages: &[AppLanguage]) {
    for language in languages {
        for (name, open) in SCREENS {
            let size = vec2(640.0, 480.0);
            let mut harness = open(Scene { size, language: *language, ..Scene::default() });
            let title = format!("language_{}_{name}", language.code());
            nothing_leaves_the_window(&harness, size, &title);
            save(&mut harness, &title);
        }
    }
}

#[test]
fn the_ones_near_latin() {
    use AppLanguage::{Catalan, French, German, Italian, Portuguese, Spanish};
    look(&[Spanish, Portuguese, French, Italian, German, Catalan]);
}

#[test]
fn the_ones_with_other_signs() {
    use AppLanguage::{Dutch, Indonesian, Polish, Russian, Turkish};
    look(&[Dutch, Polish, Russian, Turkish, Indonesian]);
}

#[test]
fn the_ones_of_the_east() {
    use AppLanguage::{Chinese, Japanese, Korean};
    look(&[Japanese, Chinese, Korean]);
}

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
