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
    walk(Scene::open, 8);
}

#[test]
fn every_control_of_the_gallery_shows_its_ring() {
    walk(Scene::open_gallery, 12);
}

#[test]
fn every_control_of_the_empty_editor_shows_its_ring() {
    // Home, 4 of zoom less the disabled one, and 8 shapes.
    walk(Scene::open_editor, 12);
}

#[test]
fn every_shape_and_connector_shows_its_ring() {
    // Home, undo, 4 of zoom, 8 shapes of the panel, 4 drawn and 3 connectors.
    walk(Scene::open_sample, 21);
}

#[test]
fn every_control_of_the_inspector_shows_its_ring() {
    // The same, with 4 more commands, 4 fields and 7 colors.
    walk(Scene::open_selected, 36);
}

#[test]
fn a_click_shows_no_ring() {
    let mut harness = Scene::default().open();
    let rect = harness.get_by_label("Dark").rect();
    harness.get_by_label("Dark").click();
    harness.run();
    assert_eq!(focused(&harness), None);
    assert_eq!(ring_pixels(&mut harness, rect), 0);
}
