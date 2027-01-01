//! A formula that is written by itself, and that turns into others:
//! `cargo test --test yuragi_tests film_of_formulas -- --ignored`.

use egui::Key;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::Motion;

use crate::helpers::Scene;
use crate::helpers::film::Film;

/// Each one comes from the one before.
const STEPS: [&str; 4] =
    [r"a^2 + b^2 = c^2", r"a^2 = c^2 - b^2", r"a = \sqrt{c^2 - b^2}", r"a = \sqrt{(c + b)(c - b)}"];

fn write(film: &mut Film, text: &str) {
    let editor = film.harness.state_mut().editor_mut();
    editor.open_math();
    text.clone_into(&mut editor.math_mut().unwrap().text);
    film.wait(40);
    film.harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::Enter);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_formulas() {
    let language = AppLanguage::Spanish;
    let open =
        |size| Scene { size, language, motion: Motion::Full, ..Scene::default() }.open_editor();
    let mut film = Film::with("formulas", open);
    film.wait(20);
    film.harness.state_mut().editor_mut().open_math();
    film.wait(30);
    let texts = language.texts();
    for name in [texts.math_gauss, texts.math_turn, texts.math_fluids] {
        let place = film.harness.get_by_label(name).rect().center();
        film.go(place, 16);
        film.click();
        film.wait(30);
    }
    film.harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::Enter);
    // Away from the edge of a panel, which shows that it can be pulled.
    film.go(egui::pos2(260.0, 560.0), 20);
    film.wait(110);
    let editor = film.harness.state_mut().editor_mut();
    editor.delete_selection();
    film.wait(20);
    let editor = film.harness.state_mut().editor_mut();
    let middle = editor.camera.view().center();
    editor.camera.zoom_by(2.0, middle);
    write(&mut film, STEPS[0]);
    film.wait(80);
    for text in &STEPS[1..] {
        write(&mut film, text);
        film.wait(80);
    }
}
