//! The panels around the canvas, where the person puts them.

use std::cell::RefCell;
use std::rc::Rc;

use egui::{Key, Modifiers, Pos2, Rect, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::theme::YuragiSizes;
use yuragi::features::editor::{
    Desk, DeskPlace, DeskRepository, DeskState, FileDeskRepository, PanelKind,
};

use crate::helpers::{AppHarness, Scene};

#[derive(Clone, Default)]
pub struct FakeDesk(Rc<RefCell<Desk>>);

impl DeskRepository for FakeDesk {
    fn load(&self) -> Desk {
        self.0.borrow().clone()
    }

    fn save(&self, desk: &Desk) {
        *self.0.borrow_mut() = desk.clone();
    }
}

fn view(harness: &AppHarness) -> Rect {
    harness.state().editor().camera.view()
}

/// Takes a panel by its grip and leaves it somewhere.
fn pull(harness: &mut AppHarness, name: &str, to: Pos2) {
    let from = harness.get_by_label(&format!("Move “{name}”")).rect().center();
    harness.drag_at(from);
    harness.run();
    for part in [0.1, 0.5, 1.0] {
        harness.hover_at(from.lerp(to, part));
        harness.run();
    }
    harness.drop_at(to);
    harness.run();
}

#[test]
fn a_panel_goes_to_the_side_where_it_is_left() {
    let mut harness = Scene::default().open_editor();
    let was = view(&harness);
    pull(&mut harness, "Figures", pos2(1000.0, 300.0));
    let spot = harness.state_mut().desk_mut().spot(PanelKind::Shapes);
    assert_eq!(spot.place, DeskPlace::Right);
    let now = view(&harness);
    assert!(now.left() < 1.0 && now.right() < was.right() - 100.0, "{now:?}");
    pull(&mut harness, "Figures", pos2(500.0, 590.0));
    assert!(view(&harness).bottom() < was.bottom() - 100.0);
    // There, the drawings go in rows.
    let [one, two] = ["Rectangle", "Ellipse"].map(|name| harness.get_by_label(name).rect());
    assert!((one.top() - two.top()).abs() < 1.0 && one.right() <= two.left());
}

#[test]
fn a_loose_panel_covers_nothing_by_accident_and_is_used() {
    let mut harness = Scene::default().open_editor();
    pull(&mut harness, "Figures", pos2(500.0, 200.0));
    assert!(view(&harness).left() < 1.0, "the canvas has all the room");
    let panel = harness.get_by_label("Rectangle").rect();
    assert!(panel.center().x > 300.0);
    harness.get_by_label("Rectangle").click();
    harness.run();
    assert_eq!(harness.state().editor().diagram().shapes().len(), 1);
    // The arrows move it, and never out of the window.
    harness.get_by_label("Move “Figures”").focus();
    harness.run();
    for _ in 0..40 {
        harness.key_press(Key::ArrowLeft);
        harness.run();
    }
    let frame = harness.state_mut().desk_mut().loose_frame(PanelKind::Shapes);
    assert!(frame.left().abs() < 1.0, "{frame:?}");
}

#[test]
fn escape_leaves_the_panel_where_it_was() {
    let mut harness = Scene::default().open_editor();
    harness.state_mut().desk_mut().reset();
    let from = harness.get_by_label("Move “Figures”").rect().center();
    harness.drag_at(from);
    harness.run();
    harness.hover_at(pos2(700.0, 300.0));
    harness.run();
    assert!(harness.state_mut().desk_mut().dragged().is_some());
    harness.key_press(Key::Escape);
    harness.run();
    harness.drop_at(pos2(700.0, 300.0));
    harness.run();
    assert!(harness.state_mut().desk_mut().is_usual());
}

#[test]
fn everything_is_done_without_a_mouse() {
    let mut harness = Scene::default().open_selected();
    harness.get_by_label("Move “Selection”").focus();
    harness.key_press(Key::Enter);
    harness.run();
    harness.get_by_label("Left").focus();
    harness.key_press(Key::Enter);
    harness.run();
    // Two in the same place are tabs: the one that came last is seen.
    assert_eq!(harness.state_mut().desk_mut().front(DeskPlace::Left), Some(PanelKind::Selection));
    assert!(harness.query_by_label("Rectangle").is_none());
    harness.get_by_label("Figures").click();
    harness.run();
    harness.get_by_label("Ellipse");
    harness.get_by_label("Panels").focus();
    harness.key_press(Key::Enter);
    harness.run();
    harness.get_by_label("As they came").click();
    harness.run();
    assert!(harness.state_mut().desk_mut().is_usual());
}

#[test]
fn a_panel_that_is_hidden_comes_back_from_the_menu() {
    let mut harness = Scene::default().open_editor();
    for is_there in [false, true] {
        harness.get_by_label("Panels").click();
        harness.run();
        harness.get_by_label("Figures").click();
        harness.run();
        harness.key_press(Key::Escape);
        harness.run();
        assert_eq!(harness.query_by_label("Rectangle").is_some(), is_there);
    }
    // The blocks open in front of the selection.
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
}

#[test]
fn where_they_are_is_kept_for_the_next_time() {
    let kept = FakeDesk::default();
    let room = Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 800.0));
    let mut desk = DeskState::load(Box::new(kept.clone()));
    desk.room = Some(room);
    desk.put(PanelKind::Film, DeskPlace::Right);
    desk.resize(PanelKind::Film, 400.0);
    desk.put_loose(PanelKind::Shapes, Rect::from_min_size(pos2(900.0, 700.0), vec2(300.0, 400.0)));
    let mut next = DeskState::load(Box::new(kept));
    next.room = Some(room);
    assert_eq!(next.spot(PanelKind::Film).place, DeskPlace::Right);
    assert!((next.size(PanelKind::Film, 100.0) - 400.0).abs() < 1.0);
    let frame = next.loose_frame(PanelKind::Shapes);
    assert!(room.contains_rect(frame), "{frame:?}");
    // In a smaller window it is still in view.
    let small = Rect::from_min_size(Pos2::ZERO, vec2(500.0, 300.0));
    next.room = Some(small);
    assert!(small.contains_rect(next.loose_frame(PanelKind::Shapes)));
}

#[test]
fn a_file_that_says_nothing_is_as_it_came() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("desk.json");
    let file = FileDeskRepository::new(Some(path.clone()));
    assert!(file.load().is_usual());
    std::fs::write(&path, "{\"spots\":{\"shapes\":{\"size\":").unwrap();
    assert!(file.load().is_usual());
    let mut desk = Desk::default();
    desk.change(PanelKind::Blocks, |spot| spot.place = DeskPlace::Left);
    file.save(&desk);
    assert_eq!(file.load(), desk);
}

#[test]
fn the_panels_of_both_sides_leave_room_to_draw() {
    for width in [640.0, 1000.0, 1600.0] {
        let scene = Scene { size: egui::vec2(width, 700.0), ..Scene::default() };
        let mut harness = scene.open_selected();
        let desk = harness.state_mut().desk_mut();
        desk.resize(PanelKind::Shapes, width);
        desk.resize(PanelKind::Selection, width);
        harness.run();
        let canvas = view(&harness);
        assert!(canvas.width() >= YuragiSizes::CANVAS_LEAST, "{width}: {canvas:?}");
    }
}
