//! A mind map that is made with the keyboard, the lanes, and the themes:
//! `cargo test --test yuragi_tests film_of_maps -- --ignored`.

use egui::{Event, Key, Modifiers, pos2, vec2};
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiDress;
use yuragi::features::editor::{Background, Diagram};
use yuragi::features::settings::Motion;

use crate::helpers::Scene;
use crate::helpers::film::Film;
use crate::helpers::lane_scenes::draw_lanes;

fn write(film: &mut Film, words: &str) {
    for letter in words.chars() {
        film.harness.event(Event::Text(letter.to_string()));
        film.wait(2);
    }
}

fn press(film: &mut Film, key: Key) {
    film.harness.key_press(key);
    film.wait(9);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_maps() {
    let language = AppLanguage::Spanish;
    let open =
        |size| Scene { size, language, motion: Motion::Full, ..Scene::default() }.open_editor();
    let mut film = Film::with("maps", open);
    film.go(pos2(1180.0, 620.0), 2);
    film.wait(10);
    film.harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::I);
    film.wait(16);
    write(&mut film, "Vacaciones");
    press(&mut film, Key::Tab);
    for (index, (name, below)) in [
        ("Comida", ["Tacos", "Mariscos"]),
        ("Transporte", ["Avión", "Camión"]),
        ("Hospedaje", ["Hotel", "Cabaña"]),
        ("Paseos", ["Playa", "Museo"]),
    ]
    .into_iter()
    .enumerate()
    {
        if index > 0 {
            press(&mut film, Key::Tab);
        }
        write(&mut film, name);
        press(&mut film, Key::Tab);
        write(&mut film, below[0]);
        press(&mut film, Key::Enter);
        press(&mut film, Key::Enter);
        write(&mut film, below[1]);
        press(&mut film, Key::Enter);
        // Back to the first one.
        let editor = film.harness.state_mut().editor_mut();
        let first = editor.diagram().shapes()[0].id;
        editor.select([first]);
        film.wait(4);
    }
    film.wait(20);
    // A branch goes to the other side, with what it has.
    let editor = film.harness.state_mut().editor_mut();
    let place = |name: &str| {
        let shape = editor.diagram().shapes().iter().find(|one| one.text == name).unwrap();
        editor.camera.to_screen(shape.frame.center())
    };
    let (food, trip) = (place("Comida"), place("Transporte"));
    film.go(food, 16);
    film.button(true);
    film.wait(4);
    film.go(trip + vec2(-10.0, -130.0), 34);
    film.button(false);
    film.wait(36);
    for dress in [YuragiDress::Vivid, YuragiDress::Pastel, YuragiDress::Yuragi] {
        let editor = film.harness.state_mut().editor_mut();
        editor.select([]);
        editor.set_background(Background { dress, ..Background::default() });
        film.wait(26);
    }
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let (lanes, _) = draw_lanes(editor);
    editor.fit_all();
    film.wait(40);
    let editor = film.harness.state_mut().editor_mut();
    editor.select([lanes[2]]);
    film.wait(14);
    film.harness.state_mut().editor_mut().reorder_lane(lanes[2], true);
    film.wait(36);
    for dress in [YuragiDress::Blueprint, YuragiDress::Chalkboard, YuragiDress::Neon] {
        let editor = film.harness.state_mut().editor_mut();
        editor.select([]);
        editor.set_background(Background { dress, ..Background::default() });
        film.wait(34);
    }
}
