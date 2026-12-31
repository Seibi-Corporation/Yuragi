//! The canvas with the mouse, from the press to the release.

use egui::{Event, Modifiers, PointerButton, Pos2, Vec2, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiCanvas;
use yuragi::features::editor::{EditorState, ObjectId, ShapeKind};

use crate::helpers::{AppHarness, Scene};

fn editor(harness: &AppHarness) -> &EditorState {
    harness.state().editor()
}

fn button(harness: &mut AppHarness, pos: Pos2, pressed: bool, modifiers: Modifiers) {
    let event = Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers };
    harness.event(event);
    harness.run();
}

fn drag(harness: &mut AppHarness, from: Pos2, to: Pos2) {
    harness.hover_at(from);
    harness.run();
    button(harness, from, true, Modifiers::NONE);
    for step in [0.3, 0.6, 1.0] {
        harness.hover_at(from.lerp(to, step));
        harness.run();
    }
    button(harness, to, false, Modifiers::NONE);
}

fn click(harness: &mut AppHarness, place: Pos2, modifiers: Modifiers) {
    harness.hover_at(place);
    harness.event(Event::ModifiersChanged(modifiers));
    harness.run();
    button(harness, place, true, modifiers);
    button(harness, place, false, modifiers);
    harness.event(Event::ModifiersChanged(Modifiers::NONE));
    harness.run();
}

fn shape(harness: &AppHarness, text: &str) -> (ObjectId, Pos2) {
    let mut shapes = editor(harness).diagram().shapes().iter();
    let found = shapes.find(|shape| shape.text == text).unwrap();
    (found.id, editor(harness).camera.to_screen(found.frame.center()))
}

/// The dot on the right of a shape.
fn right_dot(harness: &AppHarness, text: &str) -> Pos2 {
    let (id, _) = shape(harness, text);
    let frame = editor(harness).diagram().shape(id).unwrap().frame;
    editor(harness).camera.to_screen(frame.right_center()) + vec2(YuragiCanvas::DOT_DISTANCE, 0.0)
}

#[test]
fn a_shape_is_dragged_from_the_panel_to_its_place() {
    let mut harness = Scene::default().open_editor();
    let from = harness.get_by_label("Rectangle").rect().center();
    drag(&mut harness, from, pos2(600.0, 400.0));
    let new = editor(&harness).single_shape().unwrap();
    assert_eq!(new.kind, ShapeKind::Rectangle);
    let center = editor(&harness).camera.to_screen(new.frame.center());
    assert!(center.distance(pos2(600.0, 400.0)) < 8.0, "{center:?}");
}

#[test]
fn a_shape_dropped_on_a_panel_is_not_added() {
    let mut harness = Scene::default().open_editor();
    let from = harness.get_by_label("Rectangle").rect().center();
    drag(&mut harness, from, pos2(500.0, 20.0));
    assert!(editor(&harness).diagram().shapes().is_empty());
}

#[test]
fn a_shape_follows_the_pointer_and_undo_brings_it_back() {
    let mut harness = Scene::default().open_sample();
    let (id, place) = shape(&harness, "Lamp");
    let before = editor(&harness).diagram().shape(id).unwrap().frame;
    drag(&mut harness, place, place + vec2(120.0, 80.0));
    let after = editor(&harness).diagram().shape(id).unwrap().frame;
    assert!((after.min - before.min - vec2(120.0, 80.0)).length() < 8.0, "{after:?}");
    harness.get_by_label("Undo").click();
    harness.run();
    assert_eq!(editor(&harness).diagram().shape(id).unwrap().frame, before);
}

#[test]
fn a_corner_is_dragged_to_resize() {
    let mut harness = Scene::default().open_selected();
    let frame = editor(&harness).single_shape().unwrap().frame;
    let corner = editor(&harness).camera.to_screen(frame.right_bottom());
    drag(&mut harness, corner, corner + vec2(40.0, 24.0));
    let size = editor(&harness).single_shape().unwrap().frame.size();
    assert!((size - frame.size() - vec2(40.0, 24.0)).length() < 8.0, "{size:?}");
}

#[test]
fn a_dot_is_dragged_to_connect_two_shapes() {
    let mut harness = Scene::default().open_sample();
    let ((from, place), (to, target)) = (shape(&harness, "Switch"), shape(&harness, "Lamp"));
    harness.hover_at(place);
    harness.run();
    let dot = right_dot(&harness, "Switch");
    drag(&mut harness, dot, target);
    let connectors = editor(&harness).diagram().connectors();
    assert!(connectors.iter().any(|one| one.from == from && one.to == to), "{connectors:?}");
}

#[test]
fn a_click_on_a_dot_adds_a_connected_shape() {
    let mut harness = Scene::default().open_selected();
    let dot = right_dot(&harness, "Switch");
    click(&mut harness, dot, Modifiers::NONE);
    assert_eq!(editor(&harness).diagram().shapes().len(), 5);
    assert_eq!(editor(&harness).diagram().connectors().len(), 4);
}

#[test]
fn shift_adds_to_the_selection_and_the_empty_canvas_clears_it() {
    let mut harness = Scene::default().open_sample();
    let ((first, a), (second, b)) = (shape(&harness, "Switch"), shape(&harness, "Log"));
    click(&mut harness, a, Modifiers::NONE);
    click(&mut harness, b, Modifiers::SHIFT);
    assert_eq!(editor(&harness).selection().ids(), [first, second]);
    click(&mut harness, pos2(600.0, 500.0), Modifiers::NONE);
    assert!(editor(&harness).selection().is_empty());
}

#[test]
fn a_double_click_writes_and_a_click_outside_keeps_it() {
    let mut harness = Scene::default().open_sample();
    let (id, place) = shape(&harness, "Lamp");
    harness.hover_at(place);
    harness.run();
    for pressed in [true, false, true, false] {
        let (button, modifiers) = (PointerButton::Primary, Modifiers::NONE);
        harness.event(Event::PointerButton { pos: place, button, pressed, modifiers });
        harness.step();
    }
    harness.run();
    assert!(editor(&harness).draft().is_some());
    harness.event(Event::Text("!".into()));
    harness.run();
    click(&mut harness, pos2(600.0, 500.0), Modifiers::NONE);
    assert_eq!(editor(&harness).diagram().shape(id).unwrap().text, "Lamp!");
}

#[test]
fn a_connector_is_selected_on_its_line() {
    let mut harness = Scene::default().open_sample();
    let (_, place) = shape(&harness, "Switch");
    click(&mut harness, place + vec2(120.0, 0.0), Modifiers::NONE);
    let id = editor(&harness).selection().single().unwrap();
    assert!(editor(&harness).diagram().connector(id).is_some());
}

#[test]
fn the_wheel_moves_the_canvas() {
    let mut harness = Scene::default().open_sample();
    let (_, before) = shape(&harness, "Lamp");
    harness.hover_at(pos2(600.0, 400.0));
    harness.event(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -60.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Modifiers::NONE,
    });
    harness.run_steps(60);
    let moved: Vec2 = shape(&harness, "Lamp").1 - before;
    assert!((moved - vec2(0.0, -60.0)).length() < 1.0, "{moved:?}");
}

#[test]
fn a_color_changes_the_selection() {
    let mut harness = Scene::default().open_selected();
    harness.get_by_label(AppLanguage::English.texts().editor_green).click();
    harness.run();
    let swatch = editor(&harness).single_shape().unwrap().swatch;
    assert_eq!(swatch, yuragi::core::theme::YuragiSwatch::Green);
}
