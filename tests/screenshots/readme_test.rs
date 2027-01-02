//! The pictures of the README. After a change that is seen, make them again with
//! `cargo test --test yuragi_tests pictures_of_the_readme -- --ignored`.

use std::fs;

use egui::vec2;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::Appearance;

use crate::helpers::{AppHarness, Scene};

type Opens = (&'static str, Appearance, fn(Scene) -> AppHarness);

const PICTURES: [Opens; 7] = [
    ("welcome", Appearance::Light, Scene::open),
    ("library", Appearance::Light, Scene::open_library),
    ("learn", Appearance::Light, Scene::open_learn),
    ("computer", Appearance::Light, Scene::open_computer),
    ("math", Appearance::Light, Scene::open_math),
    ("plan", Appearance::Light, Scene::open_plan),
    ("logic", Appearance::Dark, Scene::open_logic),
];

#[test]
#[ignore = "it only makes the pictures of the README"]
fn pictures_of_the_readme() {
    fs::create_dir_all("docs/images").unwrap();
    for (name, appearance, open) in PICTURES {
        let (size, language) = (vec2(1280.0, 800.0), AppLanguage::English);
        let mut harness =
            open(Scene { size, appearance, language, scale: 1.5, ..Scene::default() });
        harness.run_steps(30);
        harness.render().unwrap().save(format!("docs/images/{name}.png")).unwrap();
    }
}
