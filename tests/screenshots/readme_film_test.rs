//! The moving pictures of the README, in English:
//! `cargo test --test yuragi_tests readme_film_test -- --ignored`.
//! Then `tools/readme_films.sh` joins them.

use egui::{Key, Modifiers, Pos2, Vec2, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{ObjectId, Side};
use yuragi::features::settings::{Appearance, Motion};

use crate::helpers::Scene;
use crate::helpers::film::Film;
use crate::helpers::sample_circuit::draw_circuit;
use crate::helpers::sample_film::draw_film;

fn film(name: &str, appearance: Appearance) -> Film {
    let (language, motion) = (AppLanguage::English, Motion::Full);
    let open = |size| Scene { size, appearance, language, motion, ..Scene::default() };
    Film::with(name, |size| open(size).open_editor())
}

fn write(film: &mut Film, words: &str) {
    for letter in words.chars() {
        film.harness.event(egui::Event::Text(letter.to_string()));
        film.wait(2);
    }
    film.harness.key_press(Key::Enter);
    film.wait(6);
}

fn drag(film: &mut Film, from: Pos2, to: Pos2) {
    film.go(from, 14);
    film.button(true);
    film.go(to, 24);
    film.wait(4);
    film.button(false);
    film.wait(8);
}

fn place(film: &Film, id: ObjectId, along: Vec2) -> Pos2 {
    let editor = film.harness.state().editor();
    let frame = editor.diagram().shapes().iter().find(|one| one.id == id).unwrap().frame;
    editor.camera.to_screen(frame.lerp_inside(along))
}

/// Four figures, from nothing.
#[test]
#[ignore = "it only makes the pictures of a video"]
fn draws() {
    let texts = AppLanguage::English.texts();
    let mut film = film("readme_draw", Appearance::Light);
    film.wait(8);
    let tile = film.harness.get_by_label(texts.editor_rounded).rect().center();
    drag(&mut film, tile, pos2(320.0, 260.0));
    write(&mut film, "Idea");
    for (side, words, swatch) in [
        (Side::Right, "Plan", YuragiSwatch::Blue),
        (Side::Right, "Test", YuragiSwatch::Amber),
        (Side::Bottom, "Done", YuragiSwatch::Green),
    ] {
        let editor = film.harness.state_mut().editor_mut();
        let id = editor.selection().single().unwrap();
        editor.add_neighbor(id, side).unwrap();
        editor.set_swatch(swatch);
        film.wait(8);
        write(&mut film, words);
    }
    let last = film.harness.state().editor().single_shape().unwrap().id;
    let from = place(&film, last, vec2(0.2, 0.5));
    drag(&mut film, from, from + vec2(-232.0, 60.0));
    film.harness.state_mut().editor_mut().fit_all();
    film.wait(30);
}

/// A switch turns on its lamp, and a slider fills a meter.
#[test]
#[ignore = "it only makes the pictures of a video"]
fn answers() {
    let mut film = film("readme_try", Appearance::Dark);
    let editor = film.harness.state_mut().editor_mut();
    draw_circuit(editor);
    editor.fit_all();
    film.wait(20);
    film.harness.key_press(Key::F5);
    film.wait(16);
    let ids: Vec<_> =
        film.harness.state().editor().diagram().shapes().iter().map(|shape| shape.id).collect();
    for pause in [26, 16, 26] {
        let switch = place(&film, ids[0], Vec2::splat(0.5));
        film.go(switch, 14);
        film.click();
        film.wait(pause);
    }
    let (from, to) = (place(&film, ids[2], vec2(0.05, 0.5)), place(&film, ids[2], vec2(0.9, 0.5)));
    drag(&mut film, from, to);
    film.wait(16);
    let button = place(&film, ids[4], Vec2::splat(0.5));
    film.go(button, 16);
    film.click();
    film.wait(40);
}

/// Three figures come in, one of them turns, and all go out.
#[test]
#[ignore = "it only makes the pictures of a video"]
fn moves() {
    let mut film = film("readme_film", Appearance::Light);
    draw_film(film.harness.state_mut().editor_mut());
    film.harness.key_press_modifiers(Modifiers::COMMAND, Key::T);
    film.wait(8);
    film.harness.state_mut().editor_mut().fit_all();
    film.wait(16);
    film.harness.state_mut().editor_mut().play_film(true);
    film.wait(160);
}

/// A map of ideas, only with the keyboard.
#[test]
#[ignore = "it only makes the pictures of a video"]
fn thinks() {
    let mut film = film("readme_ideas", Appearance::Light);
    film.go(pos2(1180.0, 620.0), 2);
    film.harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::I);
    film.wait(12);
    write(&mut film, "Trip");
    for (name, below) in [
        ("Food", ["Tacos", "Seafood"]),
        ("Travel", ["Plane", "Bus"]),
        ("Days", ["Beach", "Museum"]),
    ] {
        let editor = film.harness.state_mut().editor_mut();
        let first = editor.diagram().shapes()[0].id;
        editor.select([first]);
        film.wait(6);
        film.harness.key_press(Key::Tab);
        film.wait(6);
        write(&mut film, name);
        film.harness.key_press(Key::Tab);
        film.wait(6);
        write(&mut film, below[0]);
        film.harness.key_press(Key::Enter);
        film.wait(6);
        write(&mut film, below[1]);
    }
    let editor = film.harness.state_mut().editor_mut();
    editor.select([]);
    editor.fit_all();
    film.wait(40);
}
