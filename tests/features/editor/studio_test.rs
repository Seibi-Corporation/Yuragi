//! The studio, the stops, and a presentation.

use egui::{Event, Key, Modifiers, pos2};
use yuragi::features::editor::{EditorState, FilmPiece, Recipe, ShapeKind, StudioTab};

use crate::helpers::sample_film::draw_film;
use crate::helpers::{AppHarness, Scene};

const NEAR: f32 = 0.001;

fn is_near(one: f32, other: f32) -> bool {
    (one - other).abs() < NEAR
}

/// The three ideas, with a stop at 1 and another one at 3.
fn presented(is_live: bool) -> AppHarness {
    let mut harness = Scene::default().open_editor();
    let editor = harness.state_mut().editor_mut();
    draw_film(editor);
    for time in [3.0, 1.0] {
        editor.go_to(time);
        editor.toggle_stop();
    }
    editor.go_to(2.0);
    editor.reel.is_live = is_live;
    harness.run_steps(2);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::F5);
    harness.run_steps(2);
    assert!(harness.state().editor().show().is_some());
    harness
}

fn time(harness: &AppHarness) -> f32 {
    harness.state().editor().reel.time
}

#[test]
fn a_stop_comes_and_goes() {
    let mut state = EditorState::default();
    for time in [2.0, 0.5, 1.0] {
        state.go_to(time);
        state.toggle_stop();
    }
    assert_eq!(state.diagram().film().stops, [0.5, 1.0, 2.0]);
    state.go_to(1.0);
    state.toggle_stop();
    let film = state.diagram().film();
    assert_eq!(film.stops, [0.5, 2.0]);
    assert!(is_near(film.next_stop(0.5), 2.0) && is_near(film.next_stop(2.0), 5.0));
    assert!(is_near(film.last_stop(2.0), 0.5) && is_near(film.last_stop(0.5), 0.0));
    state.undo();
    assert_eq!(state.diagram().film().stops.len(), 3);
}

#[test]
fn a_live_one_waits_for_who_presents() {
    let mut harness = presented(true);
    harness.run_steps(60);
    assert!(is_near(time(&harness), 1.0), "{}", time(&harness));
    harness.key_press(Key::Space);
    harness.run_steps(6);
    assert!(time(&harness) > 1.0 && time(&harness) < 2.0);
    // While it moves, it goes to the end of the movement.
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert!(is_near(time(&harness), 3.0));
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(6);
    assert!(is_near(time(&harness), 1.0));
    // And everything is as it was when it ends.
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    let editor = harness.state().editor();
    assert!(editor.show().is_none() && editor.player().is_none());
    assert!(is_near(editor.reel.time, 2.0) && !editor.reel.is_open);
}

#[test]
fn a_video_goes_on_alone() {
    let mut harness = presented(false);
    harness.run_steps(165);
    assert!(is_near(time(&harness), 5.0), "{}", time(&harness));
    assert!(!harness.state().editor().reel.is_playing);
}

#[test]
fn a_click_goes_on_and_the_screen_comes_back() {
    let mut harness = presented(true);
    harness.run_steps(60);
    let corner = pos2(20.0, 20.0);
    harness.hover_at(corner);
    harness.run_steps(1);
    harness.drag_at(corner);
    harness.run_steps(1);
    harness.drop_at(corner);
    harness.run_steps(4);
    assert!(time(&harness) > 1.0);
    let show = harness.state_mut().editor_mut().stop_show().unwrap();
    assert!(show.gives_back_window, "it was a window before");
}

#[test]
fn the_code_and_the_tracks_say_the_same() {
    let mut harness = Scene::default().open_studio_rig();
    let code = |harness: &AppHarness| harness.state().editor().studio().unwrap().code().to_owned();
    assert!(code(&harness).contains("\"Idea\" from 0"));
    let plan = harness.state().editor().diagram().film().tracks[1].object;
    let editor = harness.state_mut().editor_mut();
    editor.nudge_piece(FilmPiece::Clip(plan, 0), yuragi::features::editor::FilmGrip::Whole, 0.2);
    harness.run();
    assert!(code(&harness).contains("at 1: slide 0.6"), "{}", code(&harness));
    // Half a word is not lost, and the film goes on as it was.
    let names = [(plan, "Plan".to_owned())];
    let before = harness.state().editor().diagram().film().clone();
    harness.state_mut().editor_mut().set_film_code("film 3\n\"Pla".to_owned(), &names);
    harness.run();
    assert_eq!(code(&harness), "film 3\n\"Pla");
    assert_eq!(harness.state().editor().studio().unwrap().problems().len(), 1);
    assert_eq!(harness.state().editor().diagram().film(), &before);
}

#[test]
fn the_studio_opens_and_closes_with_its_keys() {
    let mut harness = Scene::default().open_selected();
    let keys = Modifiers::COMMAND | Modifiers::SHIFT;
    harness.key_press_modifiers(keys, Key::T);
    harness.run();
    let view = harness.state().editor().camera.view();
    assert!((view.width() / view.height() - 16.0 / 9.0).abs() < 0.01, "{view:?}");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::T);
    harness.run();
    assert_eq!(harness.state().editor().studio().unwrap().tab, StudioTab::Assets);
    harness.key_press_modifiers(keys, Key::T);
    harness.run();
    assert!(harness.state().editor().studio().is_none());
}

fn paste(harness: &mut AppHarness, text: &str) {
    harness.event(Event::Paste(text.to_owned()));
    harness.run_steps(3);
}

#[test]
fn what_is_pasted_goes_where_it_should() {
    let mut harness = Scene::default().open_editor();
    let editor = harness.state_mut().editor_mut();
    let id = editor.add_shape(ShapeKind::Rounded, pos2(0.0, 0.0));
    editor.start_text(id, Some("Idea".to_owned()));
    editor.finish_text(0.0);
    editor.select([id]);
    harness.run();
    // What was copied here.
    harness.event(Event::Copy);
    harness.run();
    paste(&mut harness, "Idea\r\n");
    assert_eq!(harness.state().editor().diagram().shapes().len(), 2);
    // Words of another program.
    paste(&mut harness, "Buy some bread");
    let shapes = harness.state().editor().diagram().shapes();
    assert_eq!((shapes.len(), shapes[2].text.as_str()), (3, "Buy some bread"));
    // The code of a movement.
    paste(&mut harness, "0%: size 50%\n100%: size 100%");
    let editing = harness.state().editor().animation_editing().unwrap();
    assert_eq!(editing.animation.steps.len(), 2);
    harness.state_mut().editor_mut().cancel_animation();
    harness.run_steps(8);
    // And the one of a whole timeline.
    paste(&mut harness, "film 3\n\"Buy some bread\" from 1\n  at 1: pop 0.5");
    let editor = harness.state().editor();
    assert_eq!(editor.studio().unwrap().tab, StudioTab::Rig);
    let film = editor.diagram().film();
    assert_eq!(film.tracks[0].clips[0].animation.recipe, Recipe::Pop);
}
