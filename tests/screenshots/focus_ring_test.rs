//! WCAG 2.4.7 and 2.4.11: the keyboard always sees where it is.

use egui::{Vec2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::Appearance;

use crate::helpers::focus_ring_audit::{audit, focused, ring_pixels};
use crate::helpers::{AppHarness, Scene};

const WINDOWS: [(Vec2, f32); 3] =
    [(vec2(640.0, 480.0), 1.0), (vec2(1024.0, 640.0), 1.0), (vec2(640.0, 400.0), 2.0)];

pub fn walk(open: fn(Scene) -> AppHarness, controls: usize) {
    for appearance in [Appearance::Light, Appearance::Dark, Appearance::HighContrast] {
        for language in AppLanguage::ALL {
            for (size, scale) in WINDOWS {
                let scene = Scene { size, scale, appearance, language, ..Scene::default() };
                let names = audit(&mut open(scene), &format!("{scene:?}"));
                assert_eq!(names.len(), controls, "{scene:?}: {names:?}");
                // Only the first one, to count them while working.
                if std::env::var_os("YURAGI_QUICK").is_some() {
                    return;
                }
            }
        }
    }
}

#[test]
fn every_control_of_the_welcome_screen_shows_its_ring() {
    walk(Scene::open, 8);
}

#[test]
fn every_control_of_the_gallery_shows_its_ring() {
    walk(Scene::open_gallery, 10);
}

#[test]
fn every_control_of_the_empty_editor_shows_its_ring() {
    // Home, 3 of files, background, full screen, settings, 3 of zoom, the
    // test, the library, what to show, 8 shapes, the pen, the photo and 5 parts.
    walk(Scene::open_editor, 31);
}

#[test]
fn every_shape_and_connector_shows_its_ring() {
    // The same, with undo, see everything, 4 shapes and 3 connectors.
    walk(Scene::open_sample, 40);
}

#[test]
fn every_control_of_the_inspector_shows_its_ring() {
    // The same, with 4 more commands, 4 fields, 7 colors, and the name and
    // button of a widget.
    walk(Scene::open_selected, 68);
}

#[test]
fn every_control_of_the_background_shows_its_ring() {
    // The ones of the drawn diagram, 8 colors and 3 patterns.
    walk(Scene::open_background, 53);
}

#[test]
fn every_control_of_the_widgets_shows_its_ring() {
    // The ones of the drawn diagram, 5 more commands, 2 of the widget in the
    // panel, 7 colors, group, and the name and button of a widget.
    walk(Scene::open_widgets, 72);
}

#[test]
fn every_option_of_the_settings_shows_its_ring() {
    // 4 themes, and the others of the start screen.
    walk(Scene::open_settings, 12);
}

#[test]
fn every_field_of_an_action_shows_its_ring() {
    // The bars, the panel and the drawing, with the 4 lists and 2 buttons of
    // an action.
    walk(Scene::open_circuit, 66);
}

#[test]
fn every_part_shows_its_ring_while_it_is_used() {
    // Stop, and the 3 that can be used.
    walk(Scene::open_test, 4);
}

#[test]
fn every_control_of_the_curves_shows_its_ring() {
    // 2 handles, 6 curves, the name, use and cancel.
    walk(Scene::open_curve, 11);
}

#[test]
fn every_control_of_the_animations_shows_its_ring() {
    // 2 pages, 2 lists, 6 points, 7 numbers and a curve, 2 buttons, the name, the
    // seconds, the times, the code, save and cancel.
    walk(Scene::open_animation, 26);
}

#[test]
fn every_shortcut_shows_its_ring() {
    // The search, 29 actions and done.
    walk(Scene::open_shortcuts, 34);
}

#[test]
fn every_piece_shows_its_ring() {
    walk(Scene::open_blocks, 75);
}

#[test]
fn the_keyboard_does_not_leave_the_question() {
    walk(Scene::open_question, 3);
}

#[test]
fn a_click_shows_no_ring() {
    let mut harness = Scene::default().open();
    let rect = harness.get_by_label("Theme").rect();
    harness.get_by_label("Theme").click();
    harness.run();
    assert_eq!(focused(&harness), None);
    assert_eq!(ring_pixels(&mut harness, rect), 0);
}

#[test]
fn every_control_of_the_library_shows_its_ring() {
    // Back, 4 of settings, the search, a new one, 2 of files, 3 groups and 6 widgets.
    walk(Scene::open_library, 19);
}

#[test]
fn every_control_of_a_widget_on_the_table_shows_its_ring() {
    // 3 parts to use, 2 fields, 2 groups and 5 answers.
    walk(Scene::open_detail, 12);
}

#[test]
fn every_photo_shows_its_ring() {
    walk(Scene::open_pictures, 64);
}

#[test]
fn every_control_of_the_points_shows_its_ring() {
    walk(Scene::open_points, 74);
}

#[test]
fn every_control_of_the_pins_shows_its_ring() {
    walk(Scene::open_pins, 63);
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
