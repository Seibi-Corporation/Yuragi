//! The checker, the live data, the code, the plan, the rhythm, the lines of a
//! circuit and the hand: `cargo test --test yuragi_tests film_of_tools -- --ignored`.

use egui::{Key, Modifiers, pos2};
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiDress;
use yuragi::features::editor::{
    Background, Chip, ChipKind, Diagram, EditorState, FilmPiece, PinId, Recipe, ShapeKind, Source,
};
use yuragi::features::settings::Motion;

use crate::helpers::Scene;
use crate::helpers::code_scenes::draw_code;
use crate::helpers::film::Film;
use crate::helpers::lane_scenes::draw_lanes;
use crate::helpers::plan_scenes::draw_plan;
use crate::helpers::review_scenes::draw_wrong;
use crate::helpers::sample_logic::{draw_lights, wire_from};
use crate::helpers::sample_sound::song;
use crate::helpers::table_scenes::{SHEET, draw_machines, follow, workbook};

fn editor(film: &mut Film) -> &mut EditorState {
    film.harness.state_mut().editor_mut()
}

/// Another drawing in the same window.
fn other(film: &mut Film, draw: impl FnOnce(&mut EditorState)) {
    let editor = editor(film);
    editor.select([]);
    editor.replace(Diagram::default());
    draw(editor);
    editor.select([]);
    editor.fit_all();
    film.wait(24);
}

fn shortcut(film: &mut Film, modifiers: Modifiers, key: Key) {
    film.harness.key_press_modifiers(modifiers, key);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_tools() {
    let language = AppLanguage::Spanish;
    let open =
        |size| Scene { size, language, motion: Motion::Full, ..Scene::default() }.open_editor();
    let mut film = Film::with("tools", open);
    film.go(pos2(1150.0, 96.0), 2);

    other(&mut film, draw_wrong);
    shortcut(&mut film, Modifiers::NONE, Key::F7);
    film.wait(80);
    shortcut(&mut film, Modifiers::NONE, Key::F7);
    film.wait(8);

    other(&mut film, |state| {
        draw_machines(state);
    });
    let state = editor(&mut film);
    state.bring_table(&workbook());
    let path = workbook().to_string_lossy().into_owned();
    state.set_source(Some(Source { path, sheet: SHEET.to_owned(), ..Source::default() }));
    follow(state, 0.0, |state| state.live.table().is_some());
    film.wait(70);

    other(&mut film, |state| {
        state.set_source(None);
        draw_code(state);
    });
    film.wait(56);

    other(&mut film, |state| {
        draw_plan(state);
    });
    film.wait(30);
    shortcut(&mut film, Modifiers::NONE, Key::F5);
    film.wait(10);
    let middle = pos2(640.0, 380.0);
    film.go(middle, 12);
    film.button(true);
    film.wait(2);
    film.button(false);
    film.go(pos2(1150.0, 96.0), 10);
    film.wait(165);
    shortcut(&mut film, Modifiers::NONE, Key::Escape);
    film.wait(10);

    other(&mut film, |state| {
        let recipes = [Recipe::Pop, Recipe::Jelly, Recipe::Drop, Recipe::Spin];
        for (index, recipe) in recipes.into_iter().enumerate() {
            let id = state.add_shape(ShapeKind::Ellipse, pos2(index as f32 * 200.0, 0.0));
            state.select([id]);
            state.add_to_film();
            state.go_to(0.25 + index as f32 * 0.45);
            state.add_clip(recipe);
        }
        state.add_sound("Taiko".to_owned(), song(4.5, 100.0), 0.0);
        state.turn_rhythm();
        state.go_to(0.0);
    });
    let sound = editor(&mut film).diagram().film().sounds[0].id;
    editor(&mut film).select_piece(Some(FilmPiece::Sound(sound)));
    film.wait(40);
    editor(&mut film).follow_rhythm(true);
    film.wait(24);
    editor(&mut film).play_film(true);
    film.wait(135);
    editor(&mut film).play_film(false);
    editor(&mut film).toggle_film();
    film.wait(6);

    other(&mut film, |state| {
        let [_, counter, _] = draw_lights(state);
        let probe = Chip { bits: 3, ..Chip::new(ChipKind::Probe) };
        let probe = state.add_chip(probe, pos2(440.0, -100.0));
        wire_from(state, counter, PinId::OUT, probe, PinId::FIRST);
        state.shows_times = true;
    });
    shortcut(&mut film, Modifiers::NONE, Key::F5);
    film.wait(120);
    film.go(pos2(420.0, 490.0), 12);
    film.button(true);
    film.go(pos2(560.0, 490.0), 30);
    film.button(false);
    film.wait(30);
    shortcut(&mut film, Modifiers::NONE, Key::Escape);
    film.go(pos2(1150.0, 96.0), 8);

    other(&mut film, |state| {
        draw_lanes(state);
    });
    film.wait(16);
    for dress in [YuragiDress::Yuragi, YuragiDress::Chalkboard, YuragiDress::Pastel] {
        editor(&mut film).set_background(Background {
            is_hand: true,
            dress,
            ..Background::default()
        });
        film.wait(48);
    }
    film.save_sound();
}
