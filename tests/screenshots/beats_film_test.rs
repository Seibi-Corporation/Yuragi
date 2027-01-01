//! A presentation: the camera travels, and somebody points and draws over it.
//! `cargo test --test yuragi_tests film_of_beats -- --ignored`.

use egui::{Key, Pos2, Rect, pos2, vec2};
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{EditorState, FilmPiece, Label, ObjectId, Recipe, Tech};
use yuragi::features::settings::Motion;

use crate::helpers::Scene;
use crate::helpers::film::Film;

/// What is looked at, when, and what is read.
const MOMENTS: [(f32, &str); 4] = [
    (0.4, "Así viaja un mensaje por internet."),
    (3.4, "Sale de tu teléfono."),
    (6.6, "Pasa por el servidor, que busca la respuesta."),
    (10.0, "Y vuelve, en menos de un segundo."),
];

fn draw(state: &mut EditorState) {
    let things = [
        ("Tu teléfono", Label::Phone, 0.0),
        ("Internet", Label::Cloud, 300.0),
        ("Servidor", Label::Server, 600.0),
        ("Base de datos", Label::Database, 900.0),
    ];
    let ids = things.map(|(name, label, x)| {
        let id = state.add_tech(Tech::thing(name, label), pos2(x, (x / 300.0 % 2.0) * 120.0));
        state.go_to(x / 1000.0);
        state.add_clip(Recipe::Pop);
        id
    });
    for pair in ids.windows(2) {
        state.select(pair.iter().copied());
        state.connect_selection();
    }
    let near = |ids: &[ObjectId]| {
        let frames = ids.iter().map(|id| state.diagram().shape(*id).unwrap().frame);
        frames.reduce(Rect::union).unwrap().expand2(vec2(60.0, 50.0))
    };
    let views = [near(&ids), near(&ids[..1]), near(&ids[2..]), near(&ids)];
    state.select([]);
    state.reel.is_open = true;
    for ((time, words), view) in MOMENTS.into_iter().zip(views) {
        state.go_to(time);
        state.add_beat();
        state.change_beat(|beat| {
            beat.look_at(Some(view));
            words.clone_into(&mut beat.words);
        });
    }
    state.go_to(0.0);
}

/// A ring by hand.
fn ring(center: Pos2, radius: f32) -> impl Iterator<Item = Pos2> {
    (0..=40_u8).map(move |step| {
        let turn = f32::from(step) / 38.0 * std::f32::consts::TAU;
        center + vec2(turn.cos() * radius * 1.3, turn.sin() * radius)
    })
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_beats() {
    let language = AppLanguage::Spanish;
    let open =
        |size| Scene { size, language, motion: Motion::Full, ..Scene::default() }.open_editor();
    let mut film = Film::with("beats", open);
    let editor = film.harness.state_mut().editor_mut();
    draw(editor);
    let first = editor.diagram().film().beats[1].id;
    editor.select_piece(Some(FilmPiece::Beat(first)));
    editor.fit_all();
    film.wait(70);
    film.harness.state_mut().editor_mut().start_show(false);
    film.wait(190);
    film.harness.key_press(Key::L);
    for place in ring(pos2(357.0, 245.0), 95.0).chain(ring(pos2(357.0, 245.0), 95.0)) {
        film.go(place, 1);
    }
    film.wait(10);
    film.harness.key_press(Key::P);
    film.go(pos2(932.0, 275.0), 14);
    film.button(true);
    for place in ring(pos2(810.0, 275.0), 94.0) {
        film.go(place, 1);
    }
    film.button(false);
    film.wait(40);
    film.harness.key_press(Key::Z);
    film.wait(130);
}
