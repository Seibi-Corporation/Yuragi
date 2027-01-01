//! The moments of a presentation: the camera, the subtitles, the notes and what
//! is drawn over it.

use egui::{Key, Modifiers, PointerButton, Rect, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Beat, Diagram, DiagramFile, EditorState, Film, FilmGrip, FilmPiece, ShowTool,
};

use crate::helpers::Scene;
use crate::helpers::beat_scenes::draw_beats;

fn square(x: f32, size: f32) -> Rect {
    Rect::from_min_size(pos2(x, 0.0), vec2(size, size))
}

#[test]
fn a_new_one_ends_the_one_of_before() {
    let mut film = Film::default();
    let first = film.add_beat(1.0, None).unwrap();
    assert_eq!(
        (film.beat(first).unwrap().start, film.beat(first).unwrap().end()),
        (1.0, film.seconds)
    );
    let second = film.add_beat(3.0, None).unwrap();
    assert!((film.beat(first).unwrap().end() - 3.0).abs() < 0.01);
    assert_eq!(film.add_beat(3.0, None), None, "there is one already");
    // At the very end there is room for one more.
    let was = film.seconds;
    film.add_beat(was, None).unwrap();
    assert!(film.seconds > was + 1.0);
    // They stay in their order, wherever they are taken.
    film.carry(FilmPiece::Beat(second), FilmGrip::Whole, -2.5);
    assert_eq!(film.beats[0].id, second);
    film.remove(FilmPiece::Beat(second));
    assert_eq!(film.beats.len(), 2);
}

#[test]
fn the_camera_goes_from_one_view_to_the_other() {
    let mut film = Film::default();
    let home = square(0.0, 800.0);
    assert_eq!(film.view_at(1.0, home), None);
    film.add_beat(1.0, Some(square(0.0, 100.0))).unwrap();
    let id = film.add_beat(3.0, Some(square(700.0, 100.0))).unwrap();
    film.beat_mut(id).unwrap().travel = 1.0;
    let near = |one: Rect, other: Rect| {
        assert!(one.min.distance(other.min) + one.max.distance(other.max) < 0.5, "{one} {other}");
    };
    near(film.view_at(1.0, home).unwrap(), home);
    near(film.view_at(2.9, home).unwrap(), square(0.0, 100.0));
    // In the middle of a long way it sees more, to know where it goes.
    let middle = film.view_at(3.5, home).unwrap();
    assert!((middle.center().x - 400.0).abs() < 1.0 && middle.width() > 150.0, "{middle}");
    near(film.view_at(4.5, home).unwrap(), square(700.0, 100.0));
    // It never sees less than both ends, nor turns back.
    let mut last = 800.0;
    for step in 0..=12 {
        let seen = film.view_at(1.0 + step as f32 / 10.0, home).unwrap();
        assert!(seen.width() <= last + 0.01);
        last = seen.width();
    }
}

#[test]
fn they_are_kept_in_the_file() {
    let mut state = EditorState::default();
    state.set_view(square(0.0, 600.0));
    draw_beats(&mut state);
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = |text: &str| serde_json::from_str::<DiagramFile>(text).unwrap().into_draft();
    let same: Diagram = read(&text).unwrap().diagram;
    assert_eq!(same.film().beats, state.diagram().film().beats);
    let wrong = text.replacen("\"travel\":1.2", "\"travel\":-7.0", 1);
    assert_ne!(wrong, text);
    assert!(read(&wrong).is_err());
}

#[test]
fn what_is_presented_follows_them() {
    let harness = Scene::default().open_beat_show();
    let editor = harness.state().editor();
    let beat: &Beat = editor.diagram().film().beat_at(2.0).unwrap();
    let seen = editor.camera.seen();
    assert!(seen.expand(1.0).contains_rect(beat.frame().unwrap()));
    assert!(seen.center().distance(beat.frame().unwrap().center()) < 1.0);
    // Who hears the screen has the subtitle too.
    assert!(harness.query_by_label(&beat.words).is_some());
}

#[test]
fn the_pencil_draws_and_does_not_go_on() {
    let mut harness = Scene::default().open_beat_show();
    let time = harness.state().editor().reel.time;
    harness.key_press(Key::P);
    harness.run_steps(2);
    assert_eq!(harness.state().editor().ink.tool, ShowTool::Pencil);
    let press = |harness: &mut crate::helpers::AppHarness, pos, pressed| {
        harness.event(egui::Event::PointerMoved(pos));
        harness.event(egui::Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.run_steps(1);
    };
    press(&mut harness, pos2(300.0, 200.0), true);
    harness.event(egui::Event::PointerMoved(pos2(380.0, 260.0)));
    harness.run_steps(2);
    press(&mut harness, pos2(380.0, 260.0), false);
    let editor = harness.state().editor();
    assert_eq!(editor.ink.lines().len(), 2);
    assert!(editor.ink.lines()[1].len() >= 3);
    assert_eq!(editor.reel.time, time, "a line is not a click to go on");
    harness.key_press(Key::Z);
    harness.run_steps(2);
    assert_eq!(harness.state().editor().ink.lines().len(), 1);
    // Out of the presentation, nothing is left.
    harness.key_press(Key::Escape);
    harness.run();
    let editor = harness.state().editor();
    assert!(editor.show().is_none() && editor.ink.lines().is_empty());
}

#[test]
fn the_notes_are_in_their_window() {
    let mut harness = Scene::default().open_beat_show();
    let note = "Contar la historia de la cafetería.";
    assert!(harness.query_by_label(note).is_none());
    harness.key_press(Key::N);
    harness.run_steps(4);
    assert!(harness.query_by_label(note).is_some());
    let next = AppLanguage::English.texts().beats_next("Y termina cuando está listo.");
    assert!(harness.query_by_label(&next).is_some());
}

#[test]
fn the_button_keeps_what_is_seen() {
    let mut harness = Scene::default().open_film();
    let seen = harness.state().editor().camera.seen();
    harness.get_by_label(AppLanguage::English.texts().beats_add).click();
    harness.run();
    let editor = harness.state().editor();
    let frame = editor.selected_beat().unwrap().frame().unwrap();
    assert!(frame.center().distance(seen.center()) < 1.0);
    assert!(editor.shows_beat());
}
