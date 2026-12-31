//! The other half of `focus_ring_test`, so that both can go at the same time.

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

#[test]
fn every_control_of_the_workshop_shows_its_ring() {
    walk(Scene::open_workshop, 46);
}

#[test]
fn every_gate_shows_its_ring() {
    // 21 of the bars and the panel, 24 to add, 24 of the selection and the 24
    // gates of the diagram, that are told apart by their numbers.
    walk(Scene::open_gates, 94);
}

#[test]
fn every_part_of_a_circuit_shows_its_ring() {
    // Stop, the times, the table and the two switches.
    walk(Scene::open_logic, 5);
}

#[test]
fn every_sum_shows_its_ring() {
    // 21 of the bars and the panel, 15 to add, 21 of the ALU and the 15 parts.
    walk(Scene::open_sums, 73);
}

#[test]
fn every_memory_shows_its_ring() {
    // 21 of the bars and the panel, 14 to add, 23 of the RAM and the 14 parts.
    walk(Scene::open_memory, 73);
}

#[test]
fn a_circuit_with_a_memory_shows_its_ring() {
    // Stop, the times, the table and the button.
    walk(Scene::open_lights, 4);
}

#[test]
fn every_device_shows_its_ring() {
    // 21 of the bars and the panel, 21 to add, 22 of the processor and the 12
    // parts.
    walk(Scene::open_devices, 77);
}

#[test]
fn every_key_of_a_device_shows_its_ring() {
    // Stop, the times, 8 switches, 16 keys and the keyboard.
    walk(Scene::open_devices_in_use, 27);
}

#[test]
fn a_circuit_with_a_processor_shows_its_ring() {
    // Stop, the times, the table and the button.
    walk(Scene::open_computer, 4);
}

#[test]
fn the_time_of_a_circuit_shows_its_ring() {
    // Stop, go on, one beat, the speed and the times.
    walk(Scene::open_times, 5);
}

#[test]
fn every_row_of_a_truth_table_shows_its_ring() {
    // The 4 rows and close.
    walk(Scene::open_table, 5);
}

#[test]
fn every_electric_part_shows_its_ring() {
    // 21 of the bars and the panel, 21 to add, 20 of the transistor and the 10
    // parts.
    walk(Scene::open_electric, 73);
}

#[test]
fn a_part_of_mine_shows_its_ring() {
    // 21 of the bars and the panel, 15 to add, 21 of the part, 4 shapes and 2
    // connectors.
    walk(Scene::open_own_part, 64);
}

#[test]
fn a_circuit_that_is_selected_shows_its_ring() {
    // The same without the part, connect, and the 19 of several at once.
    walk(Scene::open_circuit_selected, 64);
}

#[test]
fn every_piece_of_the_timeline_shows_its_ring() {
    // The timeline has 10 of its own, 3 bars and 7 movements. The fields of the
    // one that is selected are 9, and the ones of this moment 6.
    walk(Scene::open_film, 103);
}

#[test]
fn every_point_of_a_curve_shows_its_ring() {
    // The timeline has 10 of its own, a bar, what unfolds it and 15 points.
    walk(Scene::open_film_curves, 101);
}

#[test]
fn an_empty_timeline_shows_its_ring() {
    // The timeline has 7 of its own: 3 of the time, 2 of the sound and 2 to add.
    walk(Scene::open_empty_film, 70);
}

#[test]
fn every_sound_of_the_timeline_shows_its_ring() {
    // The timeline has 10 of its own, 3 bars, 7 movements and 3 sounds. The
    // fields of the one that is selected are 10.
    walk(Scene::open_sounds, 72);
}

#[test]
fn the_code_of_the_studio_shows_its_ring() {
    // The bars have 19, the tabs 6, the code, 5 of the drawing, 7 below it and
    // 29 of the figure.
    walk(Scene::open_studio_rig, 69);
}

#[test]
fn the_shapes_of_the_studio_show_their_ring() {
    // It ends in the canvas: there the names of the list are said again.
    walk(Scene::open_studio_model, 46);
}

#[test]
fn the_tracks_of_the_studio_show_their_ring() {
    // 19 of the bars, 4 tabs, 7 of the timeline, 3 bars, 7 movements, 5 of the
    // drawing, 7 below it and 29 of the figure.
    walk(Scene::open_studio_assets, 83);
}

#[test]
fn the_bar_of_a_presentation_shows_its_ring() {
    walk(Scene::open_show, 4);
}
