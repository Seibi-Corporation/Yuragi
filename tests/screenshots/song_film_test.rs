//! A song made with parts: `cargo test --test yuragi_tests film_of_song -- --ignored`.

use egui::Key;
use yuragi::features::editor::Diagram;
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;
use crate::helpers::sample_logic::draw_song;

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_song() {
    let mut film = Film::new("song", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let [switch, buzzer, _] = draw_song(editor);
    editor.select([buzzer]);
    editor.fit_all();
    film.wait(36);
    film.harness.key_press(Key::F5);
    film.wait(16);
    let editor = film.harness.state().editor();
    let place = editor.diagram().shape(switch).unwrap().frame.center();
    let place = editor.camera.to_screen(place);
    film.go(place, 16);
    film.click();
    film.wait(270);
    film.click();
    film.wait(16);
    film.save_sound();
}
