//! The studio: `cargo test --test yuragi_tests film_of_studio -- --ignored`.

use egui::{Key, pos2};
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{Diagram, ObjectId, ShapeKind, SoundReader, StudioTab};
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;
use crate::helpers::sample_sound::koto;

const CODE: &str = "película 4
parada 1, 2

\"Idea\" desde 0
  en 0: brotar 0.6
\"Plan\" desde 1
  en 1: deslizar 0.6
\"Listo\" desde 2
  en 2: caer 0.8
  giro: 2.8 = 0, 3.6 = 360
  color: 2.8 = verde, 3.6 = ámbar";

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_studio() {
    let mut film = Film::new("studio", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let mut ids: Vec<(ObjectId, String)> = Vec::new();
    for (index, (name, kind, swatch)) in [
        ("Idea", ShapeKind::Ellipse, YuragiSwatch::Amber),
        ("Plan", ShapeKind::Rounded, YuragiSwatch::Blue),
        ("Listo", ShapeKind::Diamond, YuragiSwatch::Green),
    ]
    .into_iter()
    .enumerate()
    {
        let id = editor.add_shape(kind, pos2(index as f32 * 320.0, 0.0));
        editor.set_swatch(swatch);
        editor.start_text(id, Some(name.to_owned()));
        editor.finish_text(0.0);
        if let Some((last, _)) = ids.last() {
            editor.select([*last, id]);
            editor.connect_selection();
        }
        ids.push((id, name.to_owned()));
    }
    editor.select([]);
    editor.fit_all();
    film.wait(24);
    film.harness.state_mut().editor_mut().toggle_studio();
    film.wait(24);

    // The code is written, and the figures follow it.
    let letters = CODE.char_indices().map(|(place, letter)| place + letter.len_utf8());
    for (index, end) in letters.enumerate() {
        let editor = film.harness.state_mut().editor_mut();
        editor.set_film_code(CODE[..end].to_owned(), &ids);
        if index % 3 == 0 {
            film.wait(1);
        }
    }
    film.wait(12);
    film.harness.state_mut().editor_mut().play_film(true);
    film.wait(130);
    film.harness.state_mut().editor_mut().open_tab(StudioTab::Assets);
    film.wait(16);
    let song = SoundReader::from_voice(&koto(4.0, 220.0, 24_000), 24_000);
    film.harness.state_mut().editor_mut().add_sound("Koto".to_owned(), song, 0.0);
    film.wait(30);

    // It is presented: it waits for a click in each stop.
    film.go(pos2(1000.0, 640.0), 8);
    let editor = film.harness.state_mut().editor_mut();
    editor.reel.is_live = true;
    film.wait(16);
    film.harness.state_mut().editor_mut().start_show(false);
    film.wait(60);
    for _ in 0..2 {
        film.click();
        film.wait(75);
    }
    film.harness.key_press(Key::Escape);
    film.wait(20);
    film.save_sound();
}
