//! The timeline: `cargo test --test yuragi_tests film_of_reel -- --ignored`.

use egui::{Pos2, pos2};
use yuragi::features::editor::{Diagram, FilmPiece, ObjectId, Recipe};
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;
use crate::helpers::sample_film::draw_film;

/// Where a piece is at this part of its width.
fn piece(film: &Film, piece: FilmPiece, along: f32) -> Pos2 {
    let id = egui::Id::unique(("yuragi_film", piece));
    let place = film.harness.ctx.read_response(id).unwrap().rect;
    pos2(egui::lerp(place.x_range(), along), place.center().y)
}

fn drag(film: &mut Film, from: Pos2, to: Pos2) {
    film.go(from, 14);
    film.button(true);
    film.go(to, 26);
    film.button(false);
    film.wait(12);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_reel() {
    let mut film = Film::new("reel", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let [idea, plan, _]: [ObjectId; 3] = draw_film(editor);
    editor.fit_all();
    film.wait(30);
    film.harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::T);
    film.wait(8);
    film.harness.state_mut().editor_mut().fit_all();
    film.wait(16);
    film.harness.state_mut().editor_mut().play_film(true);
    film.wait(165);

    // One of them comes later, and takes longer.
    let clip = FilmPiece::Clip(plan, 0);
    let (from, to) = (piece(&film, clip, 0.5), piece(&film, clip, 1.3));
    drag(&mut film, from, to);
    let (from, to) = (piece(&film, clip, 0.99), piece(&film, clip, 1.7));
    drag(&mut film, from, to);
    // And another movement goes in the middle of the first track.
    let editor = film.harness.state_mut().editor_mut();
    editor.select([idea]);
    editor.go_to(2.6);
    film.wait(14);
    film.harness.state_mut().editor_mut().add_clip(Recipe::Jelly);
    film.wait(24);
    let editor = film.harness.state_mut().editor_mut();
    editor.select([]);
    editor.reel.selected = None;
    editor.go_to(0.0);
    film.wait(8);
    film.harness.state_mut().editor_mut().play_film(true);
    film.wait(160);
}
