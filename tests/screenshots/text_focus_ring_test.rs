//! The same as `focus_ring_test`, for UML, the window of a text and the shapes
//! in order.

use super::focus_ring_test::walk;
use crate::helpers::Scene;

#[test]
fn every_figure_of_uml_shows_its_ring() {
    walk(Scene::open_uml, 62);
}

#[test]
fn the_window_of_a_text_shows_its_ring() {
    walk(Scene::open_text, 5);
    walk(Scene::open_wrong_text, 4);
}

#[test]
fn what_goes_in_order_shows_its_ring() {
    walk(Scene::open_arranged, 74);
}

#[test]
fn the_video_shows_its_ring() {
    walk(Scene::open_video, 5);
    walk(Scene::open_video_strip, 104);
}

#[test]
fn the_lessons_show_their_ring() {
    walk(Scene::open_learn, 11);
}
