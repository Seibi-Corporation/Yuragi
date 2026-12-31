//! WCAG 2.4.7 and 2.4.11: the keyboard always sees where it is.

use egui::{Vec2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::settings::Appearance;

use crate::helpers::focus_ring_audit::{audit, focused, ring_pixels};
use crate::helpers::{AppHarness, Scene};

const WINDOWS: [(Vec2, f32); 3] =
    [(vec2(640.0, 480.0), 1.0), (vec2(1024.0, 640.0), 1.0), (vec2(640.0, 400.0), 2.0)];

fn walk(open: fn(Scene) -> AppHarness, controls: usize) {
    for appearance in [Appearance::Light, Appearance::Dark, Appearance::HighContrast] {
        for language in AppLanguage::ALL {
            for (size, scale) in WINDOWS {
                let scene = Scene { size, scale, appearance, language, ..Scene::default() };
                let names = audit(&mut open(scene), &format!("{scene:?}"));
                assert_eq!(names.len(), controls, "{scene:?}: {names:?}");
            }
        }
    }
}

#[test]
fn every_control_of_the_welcome_screen_shows_its_ring() {
    walk(Scene::open, 4);
}

#[test]
fn every_control_of_the_gallery_shows_its_ring() {
    walk(Scene::open_gallery, 7);
}

#[test]
fn every_control_of_the_empty_editor_shows_its_ring() {
    // Home, 3 of files, background, full screen, settings, 3 of zoom and 8 shapes.
    walk(Scene::open_editor, 18);
}

#[test]
fn every_shape_and_connector_shows_its_ring() {
    // The same, with undo, see everything, 4 shapes and 3 connectors.
    walk(Scene::open_sample, 27);
}

#[test]
fn every_control_of_the_inspector_shows_its_ring() {
    // The same, with 4 more commands, 4 fields, 7 colors, and the name and
    // button of a widget.
    walk(Scene::open_selected, 44);
}

#[test]
fn every_control_of_the_background_shows_its_ring() {
    // The ones of the drawn diagram, 8 colors and 3 patterns.
    walk(Scene::open_background, 38);
}

#[test]
fn every_control_of_the_widgets_shows_its_ring() {
    // The ones of the drawn diagram, 5 more commands, 2 of the widget in the
    // panel, 7 colors, group, and the name and button of a widget.
    walk(Scene::open_widgets, 44);
}

#[test]
fn every_option_of_the_settings_shows_its_ring() {
    // 4 themes, 2 languages, 2 motions, and the 4 of the start screen.
    walk(Scene::open_settings, 12);
}

#[test]
fn the_keyboard_does_not_leave_the_question() {
    walk(Scene::open_question, 3);
}

#[test]
fn a_click_shows_no_ring() {
    let mut harness = Scene::default().open();
    let rect = harness.get_by_label("Settings").rect();
    harness.get_by_label("Settings").click();
    harness.run();
    assert_eq!(focused(&harness), None);
    assert_eq!(ring_pixels(&mut harness, rect), 0);
}
