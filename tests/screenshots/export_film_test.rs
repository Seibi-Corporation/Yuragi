//! The drawing goes out of the app:
//! `cargo test --test yuragi_tests film_of_export -- --ignored`.

use egui::pos2;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{Cube, CubeKind, ShapeKind, StoryKind, Tech, TechKind};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;
use crate::helpers::sample_picture::sample_picture;

fn press(film: &mut Film, label: &str) {
    film.harness.get_by_label(label).scroll_to_me();
    film.wait(4);
    let place = film.harness.get_by_label(label).rect().center();
    film.go(place, 16);
    film.click();
    film.wait(40);
}

fn things(film: &mut Film) {
    let editor = film.harness.state_mut().editor_mut();
    let words = [
        (ShapeKind::Rounded, 0.0, "Pedido", YuragiSwatch::Vermilion),
        (ShapeKind::Diamond, 260.0, "¿Hay?", YuragiSwatch::Paper),
        (ShapeKind::Cylinder, 520.0, "Almacén", YuragiSwatch::Blue),
    ];
    let mut ids = Vec::new();
    for (kind, x, words, swatch) in words {
        let id = editor.add_shape(kind, pos2(x, 0.0));
        editor.start_text(id, Some(words.to_owned()));
        editor.finish_text(20.0);
        editor.paint(&[id], swatch);
        ids.push(id);
    }
    for pair in ids.windows(2) {
        editor.select([pair[0], pair[1]]);
        editor.connect_selection();
    }
    editor.add_picture(sample_picture(), pos2(60.0, 240.0));
    editor.add_tech(Tech::new("PostgreSQL", TechKind::Database), pos2(330.0, 230.0));
    editor.add_cube(Cube::new(CubeKind::Lever), pos2(480.0, 240.0));
    editor.select([]);
    editor.fit_all();
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_export() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("export", Appearance::Light);
    things(&mut film);
    film.wait(50);
    press(&mut film, texts.export_title);
    press(&mut film, texts.export_large);
    press(&mut film, texts.export_clear);
    for label in [texts.export_svg, texts.export_pdf] {
        press(&mut film, label);
    }
    press(&mut film, texts.common_close);
    // A story moves by itself in any chat.
    let editor = film.harness.state_mut().editor_mut();
    editor.add_page();
    editor.add_story(StoryKind::Bubble, pos2(0.0, 0.0));
    editor.select([]);
    editor.fit_all();
    film.wait(40);
    press(&mut film, texts.export_title);
    press(&mut film, texts.export_gif);
    press(&mut film, texts.export_copy);
    film.wait(60);
}
