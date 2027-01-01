//! Another part of `focus_ring_test`, so that all can go at the same time.

use super::focus_ring_test::walk;
use crate::helpers::Scene;

#[test]
fn the_window_of_a_text_shows_its_ring() {
    walk(Scene::open_text, 5);
    walk(Scene::open_wrong_text, 4);
}

#[test]
fn every_gate_shows_its_ring() {
    // 21 of the bars and the panel, 24 to add, 24 of the selection and the 24
    // gates of the diagram, that are told apart by their numbers.
    walk(Scene::open_gates, 107);
}

#[test]
fn every_part_of_a_circuit_shows_its_ring() {
    // Stop, the times, the table and the two switches.
    walk(Scene::open_logic, 5);
}

#[test]
fn every_memory_shows_its_ring() {
    // 21 of the bars and the panel, 14 to add, 23 of the RAM and the 14 parts.
    walk(Scene::open_memory, 86);
}

#[test]
fn a_circuit_with_a_memory_shows_its_ring() {
    // Stop, the times, the table and the button.
    walk(Scene::open_lights, 4);
}

#[test]
fn every_block_with_energy_shows_its_ring() {
    walk(Scene::open_cube_panel, 66);
}

#[test]
fn the_blocks_that_a_person_uses_show_their_ring() {
    // Stop, the repeater, and what is pressed.
    walk(Scene::open_cubes_in_use, 8);
}

#[test]
fn every_key_of_a_device_shows_its_ring() {
    // Stop, the times, 8 switches, 16 keys and the keyboard.
    walk(Scene::open_devices_in_use, 27);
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
fn every_branch_of_the_circuits_shows_its_ring() {
    // The bars and the panel, the search, the six branches and what is open.
    walk(Scene::open_circuits, 51);
}

#[test]
fn the_code_of_a_drawing_shows_its_ring() {
    walk(Scene::open_svg, 5);
    // Without the two that use it.
    walk(Scene::open_wrong_svg, 3);
}
