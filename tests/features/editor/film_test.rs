//! The timeline: when each object is seen, and how it moves.

use egui::pos2;
use yuragi::features::editor::{
    DiagramFile, EditorState, Film, FilmGrip, FilmPiece, ObjectId, Recipe, ShapeKind,
};

use crate::helpers::sample_film::{carry, draw_film};

const NEAR: f32 = 0.001;

/// A figure with a movement of 0.6 seconds that starts at 1.
fn one() -> (EditorState, ObjectId, FilmPiece) {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    state.go_to(1.0);
    state.add_clip(Recipe::Fade);
    let piece = state.reel.selected.unwrap();
    (state, id, piece)
}

fn opacity(state: &EditorState, id: ObjectId, time: f32) -> f32 {
    state.poses_at(time, false)[&id].opacity
}

fn span(state: &EditorState, piece: FilmPiece) -> [f32; 2] {
    let (start, end) = state.diagram().film().span(piece).unwrap();
    [start, end]
}

fn assert_near(found: [f32; 2], expected: [f32; 2]) {
    let is_near = found.iter().zip(expected).all(|(a, b)| (a - b).abs() < NEAR);
    assert!(is_near, "{found:?} {expected:?}");
}

#[test]
fn an_object_comes_in_and_goes_out() {
    let (mut state, id, _) = one();
    state.go_to(3.0);
    state.add_clip(Recipe::Fade);
    state.change_clip(|clip| clip.goes_out = true);
    let seen = [0.5, 1.0, 1.3, 1.6, 2.5, 3.0, 3.3, 3.6, 4.9].map(|time| opacity(&state, id, time));
    assert_eq!([seen[0], seen[1]], [0.0, 0.0], "not there yet");
    assert!(seen[2] > 0.2 && seen[2] < 0.8);
    assert_eq!([seen[3], seen[4], seen[5]], [1.0; 3]);
    assert!(seen[6] > 0.2 && seen[6] < 0.8);
    assert!(seen[7] < NEAR && seen[8] < NEAR, "it stays out");
}

#[test]
fn no_movement_jumps() {
    // From one picture to the next one nothing changes too much.
    let mut state = EditorState::default();
    draw_film(&mut state);
    let mut before = state.poses_at(0.0, false);
    for frame in 1..=600_u16 {
        let now = state.poses_at(f32::from(frame) / 120.0, false);
        for (id, pose) in &now {
            let was = before[id];
            // Something that is not seen can go anywhere.
            if was.opacity.min(pose.opacity) < 0.05 {
                continue;
            }
            let far = (pose.offset - was.offset).length();
            // A whole turn is the same as none.
            let turned = (pose.turn - was.turn).sin().abs();
            assert!(far < 0.25 && turned < 0.3, "{frame}: {was:?} {pose:?}");
        }
        before = now;
    }
}

#[test]
fn a_piece_is_taken_and_its_ends_are_stretched() {
    let (mut state, id, piece) = one();
    let bar = FilmPiece::Bar(id);
    assert_near(span(&state, bar), [1.0, 5.0]);
    carry(&mut state, piece, FilmGrip::Whole, 1.0, 0.0);
    assert_near(span(&state, piece), [2.0, 2.6]);
    assert_near(span(&state, bar), [2.0, 5.0]);
    carry(&mut state, piece, FilmGrip::End, 0.4, 0.0);
    assert_near(span(&state, piece), [2.0, 3.0]);
    carry(&mut state, piece, FilmGrip::Start, -0.5, 0.0);
    assert_near(span(&state, piece), [1.5, 3.0]);
    // Before its bar: the bar grows, or it would not be seen.
    carry(&mut state, piece, FilmGrip::Whole, -1.0, 0.0);
    assert_near(span(&state, bar), [0.5, 5.0]);
    // The whole bar takes its movements with it.
    carry(&mut state, bar, FilmGrip::Whole, 2.0, 0.0);
    assert_near(span(&state, piece), [2.5, 4.0]);
    assert_near([state.diagram().film().seconds, 0.0], [7.0, 0.0]);
    // Never before the start, nor shorter than something that is seen.
    carry(&mut state, bar, FilmGrip::Whole, -90.0, 0.0);
    assert_near(span(&state, bar), [0.0, 4.5]);
    carry(&mut state, bar, FilmGrip::End, -90.0, 0.0);
    assert_near(span(&state, bar), [0.0, Film::FRAME]);
}

#[test]
fn a_drag_is_one_step_to_undo() {
    let (mut state, _, piece) = one();
    let before = state.diagram().clone();
    carry(&mut state, piece, FilmGrip::Whole, 1.0, 0.0);
    carry(&mut state, piece, FilmGrip::End, 1.0, 0.0);
    state.undo();
    assert_near(span(&state, piece), [2.0, 2.6]);
    state.undo();
    assert_eq!(state.diagram(), &before);
}

#[test]
fn a_piece_stops_beside_the_others() {
    let mut state = EditorState::default();
    let [idea, plan, _] = draw_film(&mut state);
    let (first, second) = (FilmPiece::Clip(idea, 0), FilmPiece::Clip(plan, 0));
    assert_near(span(&state, second), [0.8, 1.4]);
    // 0.6 is where the first one ends.
    carry(&mut state, second, FilmGrip::Whole, -0.15, 0.1);
    assert_near(span(&state, second), [0.6, 1.2]);
    assert_near(span(&state, first), [0.0, 0.6]);
    // Not when nobody asks for it.
    carry(&mut state, second, FilmGrip::Whole, 0.1, 0.0);
    assert_near(span(&state, second), [0.7, 1.3]);
}

#[test]
fn a_movement_again_and_away() {
    let (mut state, id, piece) = one();
    state.change_clip(|clip| clip.goes_out = true);
    state.repeat_piece(piece);
    let again = state.reel.selected.unwrap();
    assert_near(span(&state, again), [1.6, 2.2]);
    assert!(state.selected_clip().unwrap().1.goes_out);
    state.remove_piece(again);
    assert_eq!(state.diagram().film().track(id).unwrap().clips.len(), 1);
    state.remove_piece(FilmPiece::Bar(id));
    assert!(state.diagram().film().is_empty());
}

#[test]
fn a_longer_or_shorter_timeline() {
    let (mut state, id, _) = one();
    state.set_film_seconds(8.0);
    assert_near(span(&state, FilmPiece::Bar(id)), [1.0, 8.0]);
    assert_eq!(opacity(&state, id, 8.0), 1.0, "at the very end it is still there");
}

#[test]
fn a_copy_takes_its_track_and_what_goes_away_leaves_none() {
    let (mut state, id, _) = one();
    state.select([id]);
    state.duplicate_selection();
    let copy = state.single_shape().unwrap().id;
    let film = state.diagram().film();
    assert_eq!(film.track(copy).unwrap().clips, film.track(id).unwrap().clips);
    state.delete_selection();
    assert!(state.diagram().film().track(copy).is_none());
}

#[test]
fn the_timeline_goes_in_the_file() {
    let mut state = EditorState::default();
    draw_film(&mut state);
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = |text: &str| serde_json::from_str::<DiagramFile>(text).unwrap().into_draft();
    assert_eq!(&read(&text).unwrap().diagram, state.diagram());
    // A track of an object that is not there, and a time under zero.
    assert!(read(&text.replacen("\"object\":1", "\"object\":99", 1)).is_err());
    assert!(read(&text.replacen("\"start\":0.0", "\"start\":-4.0", 1)).is_err());
    // A diagram that nobody moved says nothing of it.
    let still = DiagramFile::from_diagram(EditorState::default().diagram());
    assert!(!serde_json::to_string(&still).unwrap().contains("film"));
}
