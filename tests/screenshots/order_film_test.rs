//! Things in line, layers, pages, and words that are looked for:
//! `cargo test --test yuragi_tests film_of_order -- --ignored`.

use egui::{Key, Role, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::{YuragiSwatch, YuragiTheme};
use yuragi::features::editor::{Fade, ObjectId, ShapeKind};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

fn press(film: &mut Film, label: &str) {
    film.harness.get_by_label(label).scroll_to_me();
    film.wait(4);
    let place = film.harness.get_by_label(label).rect().center();
    film.go(place, 14);
    film.click();
    film.wait(14);
}

/// A few things, each one a little out of its place.
fn untidy(film: &mut Film) -> Vec<ObjectId> {
    let editor = film.harness.state_mut().editor_mut();
    let things = [
        (ShapeKind::Ellipse, 0.0, 24.0, "Agua", YuragiSwatch::Blue),
        (ShapeKind::Rounded, 196.0, -36.0, "Bomba", YuragiSwatch::Paper),
        (ShapeKind::Diamond, 460.0, 48.0, "Presión", YuragiSwatch::Amber),
        (ShapeKind::Cylinder, 640.0, -12.0, "Tanque", YuragiSwatch::Green),
    ];
    let mut ids = Vec::new();
    for (kind, x, y, words, swatch) in things {
        let id = editor.add_shape(kind, pos2(x, y));
        editor.start_text(id, Some(words.to_owned()));
        editor.finish_text(20.0);
        editor.paint(&[id], swatch);
        ids.push(id);
    }
    for pair in ids.windows(2) {
        editor.select([pair[0], pair[1]]);
        editor.connect_selection();
    }
    editor.select([]);
    editor.fit_all();
    ids
}

fn write(film: &mut Film, words: &str) {
    for letter in words.chars() {
        film.harness.input_mut().events.push(egui::Event::Text(letter.into()));
        film.wait(3);
    }
    film.wait(14);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_order() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("order", Appearance::Light);
    let ids = untidy(&mut film);
    film.wait(30);
    film.harness.state_mut().editor_mut().select(ids.clone());
    film.wait(16);
    for label in [texts.order_same_size, texts.order_middle, texts.order_across] {
        press(&mut film, label);
        film.wait(20);
    }
    // The style of one for the others.
    let editor = film.harness.state_mut().editor_mut();
    editor.select([ids[1]]);
    editor.repaint(YuragiTheme::Light, |paint| {
        paint.fill = Some([255, 214, 196, 255]);
        paint.fade = Some(Fade { to: [217, 74, 43, 255], degrees: 90.0, round: None });
    });
    film.wait(20);
    press(&mut film, texts.order_look_copy);
    film.harness.state_mut().editor_mut().select([ids[3]]);
    film.wait(12);
    press(&mut film, texts.order_look_paste);
    film.wait(24);
    // A layer for the notes, that comes and goes.
    film.harness.state_mut().editor_mut().shows_layers = true;
    film.wait(16);
    press(&mut film, texts.layers_new);
    let editor = film.harness.state_mut().editor_mut();
    let note = editor.add_shape(ShapeKind::Note, pos2(330.0, 200.0));
    editor.start_text(note, Some("Revisar cada mes".to_owned()));
    editor.finish_text(20.0);
    editor.select([]);
    film.wait(30);
    let name = texts.layers_number("2");
    for _ in 0..2 {
        press(&mut film, &texts.layers_hide(&name));
        film.wait(12);
        press(&mut film, &texts.layers_show(&name));
    }
    press(&mut film, &texts.layers_lock(&texts.layers_number("1")));
    film.harness.state_mut().editor_mut().shows_layers = false;
    film.wait(16);
    // Another page, and words that are in both.
    let editor = film.harness.state_mut().editor_mut();
    editor.change_layer(0, |layer| layer.is_locked = false);
    editor.copy_page(0, "Detalle".to_owned());
    editor.turn_to(0);
    film.wait(24);
    press(&mut film, "Detalle");
    film.wait(16);
    film.harness.state_mut().editor_mut().start_seeking();
    film.wait(12);
    write(&mut film, "bomba");
    for _ in 0..2 {
        film.harness.key_press(Key::Enter);
        film.wait(30);
    }
    let with = film.harness.get_by_role_and_label(Role::TextInput, texts.seek_with).rect().center();
    film.go(with, 12);
    film.click();
    write(&mut film, "Motor");
    press(&mut film, texts.seek_replace_all);
    film.wait(50);
}
