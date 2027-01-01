//! A diagram drawn from nothing:
//! `cargo test --test yuragi_tests film_of_draw -- --ignored`.

use egui::{Key, Pos2, Vec2, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::{YuragiBackdrop, YuragiSwatch};
use yuragi::features::editor::{Background, Pattern, Side};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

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
    film.go(to, 22);
    film.wait(4);
    film.button(false);
    film.wait(6);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_draw() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("draw", Appearance::Light);
    film.wait(10);
    let tile = film.harness.get_by_label(texts.editor_rounded).rect().center();
    drag(&mut film, tile, pos2(300.0, 260.0));
    write(&mut film, "Idea");
    for (side, words, swatch) in [
        (Side::Right, "Plan", YuragiSwatch::Blue),
        (Side::Right, "Prueba", YuragiSwatch::Amber),
        (Side::Bottom, "Listo", YuragiSwatch::Green),
    ] {
        let editor = film.harness.state_mut().editor_mut();
        let id = editor.selection().single().unwrap();
        editor.add_neighbor(id, side).unwrap();
        editor.set_swatch(swatch);
        film.wait(8);
        write(&mut film, words);
    }
    let editor = film.harness.state().editor();
    let last = editor.single_shape().unwrap().frame;
    let place = editor.camera.to_screen(last.center() - vec2(50.0, 0.0));
    drag(&mut film, place, place + Vec2::new(-232.0, 60.0));
    let editor = film.harness.state_mut().editor_mut();
    let color = YuragiBackdrop::Blue;
    editor.set_background(Background { color, pattern: Pattern::Lines, ..Background::default() });
    film.wait(24);
    let editor = film.harness.state_mut().editor_mut();
    editor.set_background(Background::default());
    editor.fit_all();
    film.wait(24);
}
