//! The panels go where the person wants:
//! `cargo test --test yuragi_tests film_of_desk -- --ignored`.

use egui::{Pos2, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;
use crate::helpers::sample_diagram::draw_sample;

fn grip(film: &Film, name: &str) -> Pos2 {
    let label = AppLanguage::Spanish.texts().desk_move(name);
    film.harness.get_by_label(&label).rect().center()
}

/// Takes a panel by its grip, goes through some places, and leaves it.
fn pull(film: &mut Film, name: &str, way: &[Pos2]) {
    let from = grip(film, name);
    film.go(from, 18);
    film.button(true);
    film.wait(4);
    for place in way {
        film.go(*place, 30);
        film.wait(12);
    }
    film.button(false);
    film.wait(26);
}

fn press(film: &mut Film, label: &str) {
    let place = film.harness.get_by_label(label).rect().center();
    film.go(place, 16);
    film.click();
    film.wait(18);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_desk() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("desk", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    let [first, _] = draw_sample(editor);
    editor.fit_all();
    film.wait(16);
    film.harness.state_mut().editor_mut().select([first]);
    film.wait(24);
    let (figures, selection) = (texts.desk_shapes, texts.desk_selection);
    pull(&mut film, figures, &[pos2(500.0, 420.0), pos2(640.0, 660.0)]);
    pull(&mut film, selection, &[pos2(760.0, 200.0), pos2(20.0, 300.0)]);
    pull(&mut film, figures, &[pos2(900.0, 160.0)]);
    // Its corner makes it larger, and the drawings go in rows.
    let corner = {
        let desk = film.harness.state_mut().desk_mut();
        desk.loose_frame(yuragi::features::editor::PanelKind::Shapes).max
    };
    film.go(corner - vec2(6.0, 6.0), 18);
    film.button(true);
    film.go(corner + vec2(180.0, -40.0), 30);
    film.button(false);
    film.wait(20);
    press(&mut film, texts.editor_triangle);
    film.wait(20);
    // The timeline opens under, and the blocks at their side.
    film.harness.state_mut().editor_mut().toggle_film();
    film.wait(24);
    film.harness.state_mut().editor_mut().toggle_blocks();
    film.wait(30);
    pull(&mut film, texts.desk_blocks, &[pos2(30.0, 300.0)]);
    press(&mut film, selection);
    film.wait(16);
    press(&mut film, texts.desk_title);
    press(&mut film, texts.desk_reset);
    film.wait(40);
}
