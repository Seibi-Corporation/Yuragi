//! The values of an object along the time, and the stretch that is seen.

use egui::{Key, Modifiers, pos2};
use yuragi::core::motion::YuragiCurve;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    CurveTarget, DiagramFile, EditorState, Film, FilmGrip, FilmLine, FilmPiece, FilmProperty,
    ObjectId, ShapeKind,
};

use crate::helpers::Scene;
use crate::helpers::sample_film::{carry, draw_curves};

const NEAR: f32 = 0.001;

fn is_near(found: f32, expected: f32) -> bool {
    (found - expected).abs() < NEAR
}

fn drawn() -> (EditorState, ObjectId) {
    let mut state = EditorState::default();
    let id = draw_curves(&mut state);
    (state, id)
}

fn line(state: &EditorState, id: ObjectId, property: FilmProperty) -> &FilmLine {
    state.diagram().film().track(id).unwrap().line(property).unwrap()
}

fn times(state: &EditorState, id: ObjectId, property: FilmProperty) -> Vec<f32> {
    line(state, id, property).points.iter().map(|point| point.time).collect()
}

#[test]
fn a_value_goes_from_a_point_to_the_next_one() {
    let (state, id) = drawn();
    let size = state.diagram().shape(id).unwrap().frame.size();
    let at = |time: f32| state.poses_at(time, false)[&id];
    assert!(is_near(at(0.0).opacity, 0.0) && is_near(at(0.6).opacity, 1.0));
    assert!(is_near(at(0.2).offset.x, 0.0), "before the first point it waits in it");
    assert!(is_near(at(1.5).offset.x * size.x, 160.0));
    assert!(is_near(at(1.5).offset.y * size.y, -160.0));
    assert!(is_near(at(4.9).offset.x * size.x, 320.0), "after the last one it stays");
    assert!(is_near(at(3.0).turn, std::f32::consts::TAU));
    let middle = at(1.0).offset.x * size.x;
    assert!(middle > 20.0 && middle < 140.0);
}

#[test]
fn no_value_jumps() {
    let (state, id) = drawn();
    let mut before = state.poses_at(0.0, false)[&id];
    for frame in 1..=600_u16 {
        let now = state.poses_at(f32::from(frame) / 120.0, false)[&id];
        assert!((now.offset - before.offset).length() < 0.1);
        assert!((now.opacity - before.opacity).abs() < 0.05);
        assert!((now.turn - before.turn).abs() < 0.12);
        before = now;
    }
}

#[test]
fn a_color_melts_into_the_next_one() {
    let (state, id) = drawn();
    let film = state.diagram().film();
    let tint = film.tint(id, 1.5).unwrap();
    assert_eq!((tint.from, tint.to), (YuragiSwatch::Blue, YuragiSwatch::Amber));
    assert!(tint.done > 0.3 && tint.done < 0.7);
    assert!(
        is_near(film.tint(id, 2.5).unwrap().done, 0.0) || film.tint(id, 2.5).unwrap().done > 0.99
    );
}

#[test]
fn the_same_moment_keeps_one_point() {
    let (mut state, id) = drawn();
    state.set_film_value(id, FilmProperty::X, 1.5, 40.0);
    assert_eq!(times(&state, id, FilmProperty::X), [0.5, 1.5, 2.5]);
    assert!(is_near(line(&state, id, FilmProperty::X).value(1.5), 40.0));
    // And what it can be has a limit.
    state.set_film_value(id, FilmProperty::Opacity, 1.0, 900.0);
    assert!(is_near(line(&state, id, FilmProperty::Opacity).value(1.0), 100.0));
}

#[test]
fn a_point_stays_between_its_neighbours() {
    let (mut state, id) = drawn();
    let point = FilmPiece::Point(id, FilmProperty::X, 1);
    carry(&mut state, point, FilmGrip::Whole, 0.5, 0.0);
    assert_eq!(times(&state, id, FilmProperty::X), [0.5, 2.0, 2.5]);
    carry(&mut state, point, FilmGrip::Whole, 9.0, 0.0);
    let last = times(&state, id, FilmProperty::X)[1];
    assert!(is_near(last, 2.5 - Film::FRAME), "{last}");
    // A point goes to the moment of another one that is near.
    carry(&mut state, point, FilmGrip::Whole, 1.47 - last, 0.1);
    assert!(is_near(times(&state, id, FilmProperty::X)[1], 1.5));
}

#[test]
fn the_points_go_along_with_their_object() {
    let (mut state, id) = drawn();
    state.go_to(1.0);
    carry(&mut state, FilmPiece::Bar(id), FilmGrip::Whole, 1.0, 0.0);
    assert_eq!(times(&state, id, FilmProperty::Turn), [1.5, 3.5, 5.0]);
}

#[test]
fn without_points_the_value_is_as_always() {
    let (mut state, id) = drawn();
    for point in 0..3 {
        state.remove_piece(FilmPiece::Point(id, FilmProperty::X, point));
    }
    assert!(state.diagram().film().track(id).unwrap().line(FilmProperty::X).is_none());
    assert!(is_near(state.poses_at(2.5, false)[&id].offset.x, 0.0));
    state.undo();
    assert_eq!(times(&state, id, FilmProperty::X), [2.5]);
}

#[test]
fn the_curve_of_a_point_and_of_a_movement_change() {
    let (mut state, id) = drawn();
    let point = FilmPiece::Point(id, FilmProperty::X, 1);
    state.edit_curve(CurveTarget::Film(point), YuragiCurve::LINEAR);
    state.use_curve();
    assert!(is_near(line(&state, id, FilmProperty::X).value(1.0), 80.0));

    state.add_clip(yuragi::features::editor::Recipe::Pop);
    let clip = state.reel.selected.unwrap();
    state.edit_curve(CurveTarget::Film(clip), YuragiCurve::LINEAR);
    state.use_curve();
    assert_eq!(state.selected_clip().unwrap().1.animation.curve, YuragiCurve::LINEAR);
}

#[test]
fn the_values_are_kept_in_the_file() {
    let (state, id) = drawn();
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = |text: &str| serde_json::from_str::<DiagramFile>(text).unwrap().into_draft();
    assert_eq!(read(&text).unwrap().diagram.film(), state.diagram().film());
    assert!(state.diagram().film().track(id).is_some());
    // A film that is not right does not come in.
    assert!(read(&text.replace("\"value\":-160.0", "\"value\":-99999.0")).is_err());
    assert!(read(&text.replace("\"time\":1.5", "\"time\":4.5")).is_err(), "not in order");
}

#[test]
fn the_stretch_goes_along_the_whole_time() {
    let (mut state, _) = drawn();
    let view = |state: &EditorState| state.film_view();
    assert_eq!(view(&state), [0.0, 5.0]);
    state.zoom_film(2.0, 2.0);
    let [from, to] = view(&state);
    assert!(is_near(to - from, 2.5) && is_near((2.0 - from) / 2.5, 0.4), "2 stays in its place");
    state.set_film_view([-3.0, -1.0]);
    assert_eq!(view(&state), [0.0, 2.0]);
    state.reveal_moment(4.0);
    assert_eq!(view(&state), [2.0, 4.0]);
    state.zoom_film(3.0, 1000.0);
    let [from, to] = view(&state);
    assert!(is_near(to - from, 0.5), "not closer than that");
    state.zoom_film(3.0, 0.0001);
    assert_eq!(view(&state), [0.0, 5.0]);
}

#[test]
fn the_keys_change_a_point_and_the_stretch() {
    let mut harness = Scene::default().open_film_curves();
    let id = harness.state().editor().single_shape().unwrap().id;
    let point = FilmPiece::Point(id, FilmProperty::Y, 1);
    let focus = |harness: &mut crate::helpers::AppHarness, id: egui::Id| {
        harness.ctx.memory_mut(|memory| memory.request_focus(id));
        harness.run();
    };
    focus(&mut harness, egui::Id::unique(("yuragi_film", point)));
    let value = |harness: &crate::helpers::AppHarness| {
        *line(harness.state().editor(), id, FilmProperty::Y).point(1).unwrap()
    };
    harness.key_press(Key::ArrowUp);
    harness.run();
    assert!(is_near(value(&harness).value, -161.0));
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    harness.run();
    assert!(is_near(value(&harness).value, -151.0));
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert!(is_near(value(&harness).time, 1.5 + Film::FRAME));

    focus(&mut harness, egui::Id::unique("yuragi_film_view").with("to"));
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
    harness.run();
    let [from, to] = harness.state().editor().film_view();
    assert!(is_near(from, 0.0) && to < 5.0, "{from} {to}");
    focus(&mut harness, egui::Id::unique(("yuragi_film", point)));
    harness.key_press(Key::Delete);
    harness.run();
    assert_eq!(line(harness.state().editor(), id, FilmProperty::Y).points.len(), 2);
}

#[test]
fn a_new_object_has_no_values() {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    state.set_swatch(YuragiSwatch::ALL[2]);
    assert!(is_near(state.film_value(id, FilmProperty::Size), 100.0));
    assert!(is_near(state.film_value(id, FilmProperty::Color), 2.0), "its own color");
}

#[test]
fn to_play_changes_nothing() {
    let mut harness = Scene::default().open_film_curves();
    let before = harness.state().editor().diagram().film().clone();
    harness.state_mut().editor_mut().go_to(0.0);
    harness.state_mut().editor_mut().select_piece(None);
    for _ in 0..80 {
        harness.run();
        let next = harness.state().editor().reel.time + 0.03;
        harness.state_mut().editor_mut().go_to(next);
    }
    assert_eq!(harness.state().editor().diagram().film(), &before);
}
