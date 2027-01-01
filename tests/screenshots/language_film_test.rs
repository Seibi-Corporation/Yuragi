//! The list of languages:
//! `cargo test --test yuragi_tests film_of_languages -- --ignored`.

use egui::{Event, Key};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::Motion;

use crate::helpers::Scene;
use crate::helpers::film::Film;

fn change(film: &mut Film, words: &str) {
    let now = film.harness.state().settings().language();
    let label = now.texts().settings_language_now(now.own_name());
    let place = film.harness.get_by_label(&label).rect().center();
    film.go(place, 24);
    film.click();
    film.wait(50);
    for letter in words.chars() {
        film.harness.event(Event::Text(letter.to_string()));
        film.wait(6);
    }
    film.wait(30);
    film.harness.key_press(Key::Enter);
    film.wait(60);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_languages() {
    let language = AppLanguage::Spanish;
    let open = |size| Scene { size, language, motion: Motion::Full, ..Scene::default() }.open();
    let mut film = Film::with("languages", open);
    film.wait(30);
    for words in ["portu", "ingl", "espa"] {
        change(&mut film, words);
    }
}
