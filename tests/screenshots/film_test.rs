//! The screens that move. `films` writes them picture by picture, to join them
//! in a video: `cargo test --test yuragi_tests films -- --ignored`.

use std::fs;
use std::path::PathBuf;

use egui::{Pos2, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use image::RgbaImage;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::{Appearance, Motion};

use crate::helpers::{AppHarness, Scene};

fn moving(appearance: Appearance) -> AppHarness {
    let size = vec2(1280.0, 720.0);
    let language = AppLanguage::Spanish;
    Scene { size, appearance, language, motion: Motion::Full, ..Scene::default() }.open()
}

fn picture(harness: &mut AppHarness) -> RgbaImage {
    harness.render().unwrap()
}

#[test]
fn the_start_screen_moves_and_stays_still_when_asked() {
    let mut harness = moving(Appearance::Light);
    let first = picture(&mut harness);
    harness.run_steps(15);
    assert_ne!(first, picture(&mut harness), "the drops float");

    let mut harness = Scene::default().open();
    let first = picture(&mut harness);
    harness.run_steps(15);
    assert_eq!(first, picture(&mut harness), "with less movement they rest");
}

#[test]
fn the_drops_never_go_under_the_words() {
    let mut harness = moving(Appearance::Light);
    let background = *picture(&mut harness).get_pixel(5, 5);
    let title = harness.get_by_label(AppLanguage::Spanish.texts().welcome_starts);
    let below = title.rect().top() as u32 - 8;
    // The column between the words and the drops stays clean all the time.
    for _ in 0..60 {
        harness.run_steps(10);
        let picture = picture(&mut harness);
        let column = 160 + 560 + 4;
        for y in 0..below {
            assert_eq!(*picture.get_pixel(column, y), background, "at {y}");
        }
        // Nor do they reach what there is to open, as far as the scroll bar.
        for x in 0..picture.width() - 16 {
            assert_eq!(*picture.get_pixel(x, below), background, "over the cards, at {x}");
        }
    }
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn films() {
    for (name, appearance, pictures) in
        [("light", Appearance::Light, 300), ("dark", Appearance::Dark, 150)]
    {
        let folder = PathBuf::from("build/films").join(name);
        fs::create_dir_all(&folder).unwrap();
        let mut harness = moving(appearance);
        for number in 0..pictures {
            harness.hover_at(pointer(number));
            harness.step();
            picture(&mut harness).save(folder.join(format!("{number:04}.png"))).unwrap();
        }
    }
}

/// It waits, and then crosses the drops.
fn pointer(number: u32) -> Pos2 {
    let along = (number as f32 - 110.0).clamp(0.0, 130.0) / 130.0;
    let soft = along * along * (3.0 - 2.0 * along);
    pos2(740.0, 620.0).lerp(pos2(1150.0, 180.0), soft)
}
