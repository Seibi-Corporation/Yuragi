//! The same as `focus_ring_test`, for the timeline, the studio, the videos and
//! the lessons.

use super::focus_ring_test::walk;
use crate::helpers::Scene;

#[test]
fn the_video_shows_its_ring() {
    walk(Scene::open_video, 5);
    walk(Scene::open_video_strip, 127);
}

#[test]
fn the_lessons_show_their_ring() {
    walk(Scene::open_learn, 11);
}

#[test]
fn every_control_of_the_workshop_shows_its_ring() {
    walk(Scene::open_workshop, 55);
}

#[test]
fn a_part_of_mine_shows_its_ring() {
    // 21 of the bars and the panel, 15 to add, 21 of the part, 4 shapes and 2
    // connectors.
    walk(Scene::open_own_part, 84);
}

#[test]
fn every_piece_of_the_timeline_shows_its_ring() {
    // The timeline has 10 of its own, 3 bars and 7 movements. The fields of the
    // one that is selected are 9, and the ones of this moment 6.
    walk(Scene::open_film, 126);
}

#[test]
fn every_point_of_a_curve_shows_its_ring() {
    // The timeline has 10 of its own, a bar, what unfolds it and 15 points.
    walk(Scene::open_film_curves, 124);
}

#[test]
fn an_empty_timeline_shows_its_ring() {
    // The timeline has 7 of its own: 3 of the time, 2 of the sound and 2 to add.
    walk(Scene::open_empty_film, 93);
}

#[test]
fn every_sound_of_the_timeline_shows_its_ring() {
    // The timeline has 10 of its own, 3 bars, 7 movements and 3 sounds. The
    // fields of the one that is selected are 10.
    walk(Scene::open_sounds, 87);
}

#[test]
fn the_code_of_the_studio_shows_its_ring() {
    // The bars have 19, the tabs 6, the code, 5 of the drawing, 7 below it and
    // 29 of the figure.
    walk(Scene::open_studio_rig, 84);
}

#[test]
fn the_shapes_of_the_studio_show_their_ring() {
    // It ends in the canvas: there the names of the list are said again.
    walk(Scene::open_studio_model, 54);
}

#[test]
fn the_tracks_of_the_studio_show_their_ring() {
    // 19 of the bars, 4 tabs, 7 of the timeline, 3 bars, 7 movements, 5 of the
    // drawing, 7 below it and 29 of the figure.
    walk(Scene::open_studio_assets, 98);
}

#[test]
fn the_bar_of_a_presentation_shows_its_ring() {
    walk(Scene::open_show, 7);
}

#[test]
fn the_moments_show_their_ring() {
    walk(Scene::open_beats, 84);
}

#[test]
fn the_presentation_of_a_moment_shows_its_ring() {
    walk(Scene::open_beat_show, 8);
}

#[test]
fn the_rhythm_shows_its_ring() {
    walk(Scene::open_rhythm, 73);
}
