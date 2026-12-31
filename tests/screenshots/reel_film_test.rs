//! The timeline: `cargo test --test yuragi_tests film_of_reel -- --ignored`.

use egui::{Pos2, pos2};
use yuragi::features::editor::{Diagram, FilmPiece, FilmProperty, ObjectId, Recipe, SoundReader};
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;
use crate::helpers::fake_sound::FakeSound;
use crate::helpers::sample_film::{draw_curves, draw_film};
use crate::helpers::sample_sound::koto;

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

/// `cargo test --test yuragi_tests film_of_curves -- --ignored`.
#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_curves() {
    let mut film = Film::new("curves", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let id = draw_curves(editor);
    film.harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::T);
    film.wait(8);
    let editor = film.harness.state_mut().editor_mut();
    let place = egui::Rect::from_min_max(pos2(-240.0, -200.0), pos2(560.0, 60.0));
    editor.camera.fit(place);
    film.wait(16);
    film.harness.state_mut().editor_mut().play_film(true);
    film.wait(130);
    film.harness.state_mut().editor_mut().play_film(false);
    film.harness.state_mut().editor_mut().go_to(1.5);
    film.wait(12);

    // The top of the jump goes higher up, and comes a little later.
    let top = FilmPiece::Point(id, FilmProperty::Y, 1);
    let from = piece(&film, top, 0.5);
    drag(&mut film, from, from + egui::vec2(50.0, 0.0));
    let x = FilmPiece::Point(id, FilmProperty::X, 1);
    let from = piece(&film, x, 0.5);
    drag(&mut film, from, from + egui::vec2(50.0, 0.0));
    // A closer look with the bar of below, that goes along.
    let handle = egui::Id::unique("yuragi_film_view").with("to");
    let from = film.harness.ctx.read_response(handle).unwrap().rect.center();
    drag(&mut film, from, from - egui::vec2(560.0, 0.0));
    let whole = egui::Id::unique("yuragi_film_view");
    let from = film.harness.ctx.read_response(whole).unwrap().rect.center();
    drag(&mut film, from, from + egui::vec2(260.0, 0.0));
    drag(&mut film, from + egui::vec2(260.0, 0.0), from - egui::vec2(60.0, 0.0));
    film.harness.state_mut().editor_mut().set_film_view([0.0, 5.0]);
    let editor = film.harness.state_mut().editor_mut();
    editor.select([]);
    editor.reel.selected = None;
    editor.go_to(0.0);
    film.wait(10);
    film.harness.state_mut().editor_mut().play_film(true);
    film.wait(155);
}

/// `cargo test --test yuragi_tests film_of_sounds -- --ignored`.
#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_sounds() {
    const RATE: u32 = 24_000;
    let mut film = Film::new("sounds", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    draw_film(editor);
    editor.toggle_film();
    film.wait(4);
    film.harness.state_mut().editor_mut().fit_all();
    film.wait(24);
    // The music comes in, and it is made softer at its end.
    let music = SoundReader::from_voice(&koto(5.0, 220.0, RATE), RATE);
    film.harness.state_mut().editor_mut().add_sound("Koto".to_owned(), music, 0.0);
    film.wait(26);
    for step in 1..=24_u8 {
        let goes = f32::from(step) / 20.0;
        film.harness.state_mut().editor_mut().change_sound(|clip| clip.goes = goes);
        film.wait(1);
    }
    film.wait(12);
    // A voice over it, while everything plays.
    film.harness.state_mut().editor_mut().go_to(1.0);
    film.wait(8);
    film.harness.state_mut().editor_mut().record_voice("Voz");
    *film.sound.voice.borrow_mut() = Vec::new();
    let voice = koto(2.4, 440.0, FakeSound::RATE);
    for part in voice.chunks(FakeSound::RATE as usize / 30) {
        film.sound.voice.borrow_mut().extend(part);
        film.wait(1);
    }
    film.harness.state_mut().editor_mut().finish_voice();
    film.wait(24);
    // It is cut in two, and its second part goes a little later.
    film.harness.state_mut().editor_mut().go_to(2.2);
    film.wait(10);
    film.harness.state_mut().editor_mut().cut_sound();
    film.wait(12);
    let second = film.harness.state().editor().reel.selected.unwrap();
    let from = piece(&film, second, 0.5);
    drag(&mut film, from, from + egui::vec2(120.0, 0.0));
    let editor = film.harness.state_mut().editor_mut();
    editor.select([]);
    editor.reel.selected = None;
    editor.go_to(0.0);
    film.wait(14);
    film.harness.state_mut().editor_mut().play_film(true);
    film.wait(160);
    film.save_sound();
}
