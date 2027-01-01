//! The same for the pages, the panels that move and the windows.

use super::focus_ring_test::walk;
use crate::helpers::Scene;

#[test]
fn every_device_shows_its_ring() {
    // 21 of the bars and the panel, 21 to add, 22 of the processor and the 12
    // parts.
    walk(Scene::open_devices, 92);
}

#[test]
fn a_circuit_with_a_processor_shows_its_ring() {
    // Stop, the times, the table and the button.
    walk(Scene::open_computer, 4);
}

#[test]
fn a_circuit_that_is_selected_shows_its_ring() {
    // The same without the part, connect, and the 19 of several at once.
    walk(Scene::open_circuit_selected, 88);
}

#[test]
fn a_processor_in_the_easy_language_shows_its_ring() {
    walk(Scene::open_easy_processor, 78);
}

#[test]
fn the_own_colors_show_their_ring() {
    walk(Scene::open_paints, 88);
}

#[test]
fn panels_in_other_places_show_their_ring() {
    walk(Scene::open_desk, 84);
}

#[test]
fn panels_in_tabs_show_their_ring() {
    walk(Scene::open_tabs, 68);
}

#[test]
fn a_panel_under_the_canvas_shows_its_ring() {
    walk(Scene::open_low, 48);
}

#[test]
fn the_pages_show_their_ring() {
    walk(Scene::open_pages, 51);
    walk(Scene::open_pages_menu, 8);
}

#[test]
fn the_layers_show_their_ring() {
    walk(Scene::open_layers, 63);
}

#[test]
fn what_goes_in_line_shows_its_ring() {
    walk(Scene::open_order, 95);
}

#[test]
fn the_bar_that_looks_for_words_shows_its_ring() {
    walk(Scene::open_seeking, 91);
}

#[test]
fn the_window_that_exports_shows_its_ring() {
    walk(Scene::open_export, 11);
    walk(Scene::open_export_image, 11);
}

#[test]
fn what_records_shows_its_ring() {
    walk(Scene::open_record, 9);
    walk(Scene::open_record_strip, 41);
    walk(Scene::open_record_float, 10);
}

#[test]
fn a_link_shows_its_ring() {
    walk(Scene::open_link, 88);
}

/// The field, and what has those letters.
#[test]
fn the_finder_shows_its_ring() {
    walk(Scene::open_finder, 6);
}

#[test]
fn the_menu_of_the_right_button_shows_its_ring() {
    walk(Scene::open_context_menu, 14);
}

#[test]
fn the_folded_sections_show_their_ring() {
    walk(Scene::open_folded, 73);
}

#[test]
fn the_last_diagrams_show_their_ring() {
    walk(Scene::open_recents, 18);
}
