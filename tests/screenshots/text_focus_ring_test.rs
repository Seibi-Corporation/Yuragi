//! The other half of `focus_ring_test`, so that both can go at the same time.

use super::focus_ring_test::walk;
use crate::helpers::Scene;

#[test]
fn every_figure_of_uml_shows_its_ring() {
    walk(Scene::open_uml, 69);
}

#[test]
fn the_window_of_a_text_shows_its_ring() {
    walk(Scene::open_text, 5);
    walk(Scene::open_wrong_text, 4);
}

#[test]
fn what_goes_in_order_shows_its_ring() {
    walk(Scene::open_arranged, 92);
}

#[test]
fn every_gate_shows_its_ring() {
    // 21 of the bars and the panel, 24 to add, 24 of the selection and the 24
    // gates of the diagram, that are told apart by their numbers.
    walk(Scene::open_gates, 102);
}

#[test]
fn every_part_of_a_circuit_shows_its_ring() {
    // Stop, the times, the table and the two switches.
    walk(Scene::open_logic, 5);
}

#[test]
fn every_sum_shows_its_ring() {
    // 21 of the bars and the panel, 15 to add, 21 of the ALU and the 15 parts.
    walk(Scene::open_sums, 81);
}

#[test]
fn every_memory_shows_its_ring() {
    // 21 of the bars and the panel, 14 to add, 23 of the RAM and the 14 parts.
    walk(Scene::open_memory, 81);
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
    walk(Scene::open_devices, 87);
}

#[test]
fn every_block_with_energy_shows_its_ring() {
    walk(Scene::open_cube_panel, 62);
}

#[test]
fn the_blocks_that_a_person_uses_show_their_ring() {
    // Stop, the repeater, and what is pressed.
    walk(Scene::open_cubes_in_use, 8);
}

#[test]
fn every_story_shows_its_ring() {
    walk(Scene::open_stories, 113);
}

#[test]
fn the_buttons_of_a_story_show_their_ring() {
    // Stop, back, play and next.
    walk(Scene::open_story_in_use, 4);
}

#[test]
fn every_card_of_a_technology_shows_its_ring() {
    walk(Scene::open_techs, 58);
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
    walk(Scene::open_electric, 81);
}

#[test]
fn a_circuit_that_is_selected_shows_its_ring() {
    // The same without the part, connect, and the 19 of several at once.
    walk(Scene::open_circuit_selected, 82);
}

#[test]
fn every_branch_of_the_circuits_shows_its_ring() {
    // The bars and the panel, the search, the six branches and what is open.
    walk(Scene::open_circuits, 50);
}

#[test]
fn the_compiler_shows_its_ring() {
    // The program, the three steps, what is seen, and the three buttons.
    walk(Scene::open_compiler, 8);
    walk(Scene::open_compiler_orders, 8);
    // Without the two that use it.
    walk(Scene::open_wrong_compiler, 6);
}

#[test]
fn a_processor_in_the_easy_language_shows_its_ring() {
    walk(Scene::open_easy_processor, 72);
}

#[test]
fn the_code_of_a_drawing_shows_its_ring() {
    walk(Scene::open_svg, 5);
    // Without the two that use it.
    walk(Scene::open_wrong_svg, 3);
}

#[test]
fn the_own_colors_show_their_ring() {
    walk(Scene::open_paints, 82);
}

#[test]
fn panels_in_other_places_show_their_ring() {
    walk(Scene::open_desk, 78);
}

#[test]
fn panels_in_tabs_show_their_ring() {
    walk(Scene::open_tabs, 66);
}

#[test]
fn a_panel_under_the_canvas_shows_its_ring() {
    walk(Scene::open_low, 46);
}

#[test]
fn the_pages_show_their_ring() {
    walk(Scene::open_pages, 49);
    walk(Scene::open_pages_menu, 8);
}

#[test]
fn the_layers_show_their_ring() {
    walk(Scene::open_layers, 61);
}

#[test]
fn what_goes_in_line_shows_its_ring() {
    walk(Scene::open_order, 89);
}

#[test]
fn the_bar_that_looks_for_words_shows_its_ring() {
    walk(Scene::open_seeking, 85);
}

#[test]
fn the_window_that_exports_shows_its_ring() {
    walk(Scene::open_export, 11);
    walk(Scene::open_export_image, 11);
}

#[test]
fn what_records_shows_its_ring() {
    walk(Scene::open_record, 9);
    walk(Scene::open_record_strip, 39);
    walk(Scene::open_record_float, 10);
}

#[test]
fn a_link_shows_its_ring() {
    walk(Scene::open_link, 82);
}
