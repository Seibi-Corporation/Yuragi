//! Draws every screen in the 3 themes, 4 windows and 2 languages, checks that
//! nothing leaves the window and writes the pictures to `build/screenshots/`.

use std::fs;
use std::path::PathBuf;

use egui::{Vec2, vec2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::Appearance;

use crate::helpers::sample_circuit::draw_script;
use crate::helpers::{AppHarness, Scene};

/// Name, size and scale. The last one is text at 200% (WCAG 1.4.4).
const WINDOWS: [(&str, Vec2, f32); 4] = [
    ("small", vec2(640.0, 480.0), 1.0),
    ("laptop", vec2(1024.0, 640.0), 1.0),
    ("desktop", vec2(1440.0, 900.0), 1.0),
    ("zoom200", vec2(640.0, 400.0), 2.0),
];
const THEMES: [(&str, Appearance); 3] = [
    ("light", Appearance::Light),
    ("dark", Appearance::Dark),
    ("high_contrast", Appearance::HighContrast),
];

fn every_scene(name: &str, open: fn(Scene) -> AppHarness) {
    for (window, size, scale) in WINDOWS {
        for (theme, appearance) in THEMES {
            for (code, language) in [("en", AppLanguage::English), ("es", AppLanguage::Spanish)] {
                let scene = Scene { size, scale, appearance, language, ..Scene::default() };
                let mut harness = open(scene);
                let title = format!("{name}_{theme}_{window}_{code}");
                nothing_leaves_the_window(&harness, size, &title);
                save(&mut harness, &title);
            }
        }
    }
}

fn nothing_leaves_the_window(harness: &AppHarness, size: Vec2, title: &str) {
    for node in harness.query_all_by(|node| node.label().is_some()) {
        let rect = node.rect();
        let inside = rect.left() >= 0.0 && rect.right() <= size.x;
        assert!(inside, "{title}: {:?} is at {rect:?}", node.accesskit_node().label());
    }
}

fn save(harness: &mut AppHarness, title: &str) {
    let folder = PathBuf::from("build/screenshots");
    fs::create_dir_all(&folder).unwrap();
    harness.render().unwrap().save(folder.join(format!("{title}.png"))).unwrap();
}

#[test]
fn welcome() {
    every_scene("welcome", Scene::open);
}

#[test]
fn gallery() {
    every_scene("gallery", Scene::open_gallery);
}

#[test]
fn editor_empty() {
    every_scene("editor_empty", Scene::open_editor);
}

#[test]
fn editor_sample() {
    every_scene("editor_sample", Scene::open_sample);
}

#[test]
fn editor_selected() {
    every_scene("editor_selected", Scene::open_selected);
}

#[test]
fn editor_background() {
    every_scene("editor_background", Scene::open_background);
}

#[test]
fn editor_question() {
    every_scene("editor_question", Scene::open_question);
}

#[test]
fn editor_recovered() {
    every_scene("editor_recovered", Scene::open_recovered);
}

#[test]
fn editor_widgets() {
    every_scene("editor_widgets", Scene::open_widgets);
}

#[test]
fn settings() {
    every_scene("settings", Scene::open_settings);
}

#[test]
fn editor_circuit() {
    every_scene("editor_circuit", Scene::open_circuit);
}

#[test]
fn editor_test() {
    every_scene("editor_test", |scene| {
        let mut harness = scene.open_test();
        // Light the lamp and give the motor some speed.
        let ids: Vec<_> = {
            let shapes = harness.state().editor().diagram().shapes();
            shapes.iter().map(|shape| shape.id).collect()
        };
        let player = harness.state_mut().editor_mut().player_mut().unwrap();
        player.press(ids[0]);
        player.slide(ids[2], 65.0);
        harness.run();
        harness
    });
}

#[test]
fn editor_curve() {
    every_scene("editor_curve", Scene::open_curve);
}

#[test]
fn editor_animation() {
    every_scene("editor_animation", Scene::open_animation);
}

#[test]
fn shortcuts() {
    every_scene("shortcuts", Scene::open_shortcuts);
}

#[test]
fn editor_gestures() {
    every_scene("editor_gestures", |scene| {
        let mut harness = scene.open_animation();
        let editor = harness.state_mut().editor_mut();
        editor.animation_editing_mut().unwrap().shows_gestures = true;
        harness.run_steps(3);
        harness
    });
}

#[test]
fn editor_blocks() {
    every_scene("editor_blocks", |scene| {
        let mut harness = scene.open_blocks();
        draw_script(harness.state_mut().editor_mut());
        harness.run();
        harness
    });
}

#[test]
fn editor_pictures() {
    every_scene("editor_pictures", Scene::open_pictures);
}

#[test]
fn library() {
    every_scene("library", Scene::open_library);
}

#[test]
fn library_empty() {
    every_scene("library_empty", Scene::open_empty_library);
}

#[test]
fn library_detail() {
    every_scene("library_detail", Scene::open_detail);
}

#[test]
fn editor_points() {
    every_scene("editor_points", Scene::open_points);
}

#[test]
fn editor_drawings() {
    every_scene("editor_drawings", Scene::open_drawings);
}

#[test]
fn workshop() {
    every_scene("workshop", Scene::open_workshop);
}

#[test]
fn editor_pins() {
    every_scene("editor_pins", Scene::open_pins);
}

#[test]
fn editor_gates() {
    every_scene("editor_gates", Scene::open_gates);
}

#[test]
fn editor_logic() {
    every_scene("editor_logic", Scene::open_logic);
}

#[test]
fn editor_sums() {
    every_scene("editor_sums", Scene::open_sums);
}

#[test]
fn editor_memory() {
    every_scene("editor_memory", Scene::open_memory);
}

#[test]
fn editor_lights() {
    every_scene("editor_lights", Scene::open_lights);
}

#[test]
fn editor_devices() {
    every_scene("editor_devices", Scene::open_devices);
}

#[test]
fn editor_devices_in_use() {
    every_scene("editor_devices_in_use", Scene::open_devices_in_use);
}

#[test]
fn editor_computer() {
    every_scene("editor_computer", Scene::open_computer);
}

#[test]
fn editor_times() {
    every_scene("editor_times", Scene::open_times);
}

#[test]
fn editor_table() {
    every_scene("editor_table", Scene::open_table);
}

#[test]
fn editor_electric() {
    every_scene("editor_electric", Scene::open_electric);
}

#[test]
fn editor_own_part() {
    every_scene("editor_own_part", Scene::open_own_part);
}

#[test]
fn editor_circuit_selected() {
    every_scene("editor_circuit_selected", Scene::open_circuit_selected);
}

#[test]
fn editor_film() {
    every_scene("editor_film", Scene::open_film);
}

#[test]
fn studio_shows() {
    every_scene("editor_studio_rig", Scene::open_studio_rig);
    every_scene("editor_studio_model", Scene::open_studio_model);
    every_scene("editor_studio_assets", Scene::open_studio_assets);
}

#[test]
fn show_shows() {
    every_scene("editor_show", Scene::open_show);
}

#[test]
fn film_sounds_shows() {
    every_scene("editor_sounds", Scene::open_sounds);
}

#[test]
fn film_curves_shows() {
    every_scene("editor_film_curves", Scene::open_film_curves);
}

#[test]
fn editor_empty_film() {
    every_scene("editor_empty_film", Scene::open_empty_film);
}
