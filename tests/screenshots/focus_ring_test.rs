//! WCAG 2.4.7 and 2.4.11: the keyboard always sees where it is.

use egui::{Vec2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::Appearance;

use crate::helpers::focus_ring_audit::{audit, focused, ring_pixels};
use crate::helpers::{AppHarness, Scene};

const WINDOWS: [(Vec2, f32); 3] =
    [(vec2(640.0, 480.0), 1.0), (vec2(1024.0, 640.0), 1.0), (vec2(640.0, 400.0), 2.0)];

/// The two whole ones in every theme, and the ones with the longest words in
/// one. With `YURAGI_LANGUAGE=fr`, only that one.
fn languages(appearance: Appearance) -> Vec<AppLanguage> {
    use AppLanguage::{English, French, German, Spanish};
    if let Ok(code) = std::env::var("YURAGI_LANGUAGE") {
        let is_it = |one: &AppLanguage| one.code() == code && appearance == Appearance::Light;
        return AppLanguage::ALL.into_iter().filter(is_it).collect();
    }
    let long = if appearance == Appearance::Light { vec![French, German] } else { Vec::new() };
    [vec![Spanish, English], long].concat()
}

pub fn walk(open: fn(Scene) -> AppHarness, controls: usize) {
    for appearance in [Appearance::Light, Appearance::Dark, Appearance::HighContrast] {
        for language in languages(appearance) {
            let quick = std::env::var("YURAGI_QUICK").ok();
            // With "zoom", the one where everything is the largest.
            let first = if quick.as_deref() == Some("zoom") { WINDOWS.len() - 1 } else { 0 };
            for (size, scale) in WINDOWS.into_iter().skip(first) {
                let scene = Scene { size, scale, appearance, language, ..Scene::default() };
                let names = audit(&mut open(scene), &format!("{scene:?}"));
                assert_eq!(names.len(), controls, "{scene:?}: {names:?}");
                // Only the first one, to count them while working.
                if quick.is_some() {
                    return;
                }
            }
        }
    }
}

#[test]
fn every_control_of_the_welcome_screen_shows_its_ring() {
    // The settings, 5 buttons, and 6 diagrams to start from.
    walk(Scene::open, 15);
}

#[test]
fn every_control_of_the_gallery_shows_its_ring() {
    walk(Scene::open_gallery, 10);
}

#[test]
fn every_control_of_the_empty_editor_shows_its_ring() {
    // Home, 3 of files, background, full screen, settings, 3 of zoom, the
    // test, the library, what to show, 8 shapes, the pen, the photo and 5 parts.
    walk(Scene::open_editor, 42);
}

#[test]
fn every_shape_and_connector_shows_its_ring() {
    // The same, with undo, see everything, 4 shapes and 3 connectors.
    walk(Scene::open_sample, 51);
}

#[test]
fn every_control_of_the_inspector_shows_its_ring() {
    // The same, with 4 more commands, 4 fields, 7 colors, and the name and
    // button of a widget.
    walk(Scene::open_selected, 89);
}

#[test]
fn every_control_of_the_background_shows_its_ring() {
    // The ones of the drawn diagram, 8 colors and 3 patterns.
    walk(Scene::open_background, 71);
}

#[test]
fn every_control_of_the_widgets_shows_its_ring() {
    // The ones of the drawn diagram, 5 more commands, 2 of the widget in the
    // panel, 7 colors, group, and the name and button of a widget.
    walk(Scene::open_widgets, 101);
}

#[test]
fn every_option_of_the_settings_shows_its_ring() {
    // 4 themes, and the others of the start screen.
    walk(Scene::open_settings, 19);
}

#[test]
fn every_field_of_an_action_shows_its_ring() {
    // The bars, the panel and the drawing, with the 4 lists and 2 buttons of
    // an action.
    walk(Scene::open_circuit, 86);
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
    walk(Scene::open_shortcuts, 52);
}

#[test]
fn every_piece_shows_its_ring() {
    walk(Scene::open_blocks, 87);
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
    walk(Scene::open_detail, 13);
}

#[test]
fn every_photo_shows_its_ring() {
    walk(Scene::open_pictures, 84);
}

#[test]
fn every_control_of_the_points_shows_its_ring() {
    walk(Scene::open_points, 95);
}

#[test]
fn every_control_of_the_pins_shows_its_ring() {
    walk(Scene::open_pins, 78);
}
