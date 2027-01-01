//! Anything by its name, and the menu of the right button:
//! `cargo test --test yuragi_tests film_of_finder -- --ignored`.

use egui::{Event, Key, Modifiers, PointerButton, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

/// Ctrl+P, some letters one by one, and Enter.
fn find(film: &mut Film, words: &str) {
    film.key(Key::P, true);
    film.key(Key::P, false);
    film.wait(16);
    for letter in words.chars() {
        film.harness.event(Event::Text(letter.to_string()));
        film.wait(4);
    }
    film.wait(28);
    film.harness.key_press(Key::Enter);
    film.wait(45);
}

fn right_button(film: &mut Film) {
    for pressed in [true, false] {
        let (pos, button) = (film.pointer(), PointerButton::Secondary);
        let modifiers = Modifiers::NONE;
        film.harness.event(Event::PointerButton { pos, button, pressed, modifiers });
        film.step();
    }
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_finder() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("finder", Appearance::Light);
    film.wait(20);
    for words in ["servidor", "postgres", "pila"] {
        find(&mut film, words);
    }
    find(&mut film, "ver todo");
    let editor = film.harness.state().editor();
    let middle = editor.diagram().shapes()[0].frame.center();
    let place = editor.camera.to_screen(middle);
    film.go(place, 24);
    right_button(&mut film);
    film.wait(40);
    // The one of the menu, and not the one of the bar.
    let rows = film.harness.query_all_by_label(texts.editor_duplicate);
    let row = rows.map(|row| row.rect().center()).max_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
    film.go(row, 20);
    film.click();
    film.wait(40);
    let view = film.harness.state().editor().camera.view();
    film.go(pos2(view.center().x, view.bottom() - 90.0), 20);
    right_button(&mut film);
    film.wait(50);
    film.harness.key_press(Key::Escape);
    film.wait(20);
    find(&mut film, "aprender");
}
