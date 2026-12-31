//! The brush of the blocks, with the mouse and with the keyboard.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiCanvas;
use yuragi::features::editor::{
    Cube, CubeBrush, CubeKind, DiagramRepository, EditorState, Example, FileDiagramRepository,
    PanelGroup, Shape, ShapeKind, Way, cell_at, corner_of,
};

use crate::helpers::{AppHarness, Scene};

fn open() -> AppHarness {
    let mut harness = Scene { size: vec2(1024.0, 3000.0), ..Scene::default() }.open_editor();
    harness.state_mut().editor_mut().panel = PanelGroup::Cubes;
    harness.run();
    harness
}

fn editor(harness: &AppHarness) -> &EditorState {
    harness.state().editor()
}

/// The mouse goes down, through some places, and up.
fn draw(harness: &mut AppHarness, places: &[Pos2]) {
    let press = |harness: &mut AppHarness, pos, pressed| {
        let modifiers = Modifiers::NONE;
        let button = PointerButton::Primary;
        harness.event(Event::PointerButton { pos, button, pressed, modifiers });
        harness.run();
    };
    harness.hover_at(places[0]);
    harness.run();
    press(harness, places[0], true);
    for place in places {
        harness.hover_at(*place);
        harness.run();
    }
    press(harness, places[places.len() - 1], false);
}

fn take(harness: &mut AppHarness, name: &str) {
    let place = harness.get_by_label(name).rect().center();
    draw(harness, &[place]);
}

fn cells(state: &EditorState) -> Vec<([i32; 2], Cube)> {
    let shapes = state.diagram().shapes().iter();
    let mut cells: Vec<_> =
        shapes.map(|shape| (cell_at(shape.frame.min), shape.cube.unwrap())).collect();
    cells.sort_by_key(|(cell, _)| *cell);
    cells
}

#[test]
fn a_fast_hand_leaves_no_holes_and_it_is_one_step() {
    let mut harness = open();
    take(&mut harness, "Energy dust");
    assert!(matches!(editor(&harness).cube_brush(), Some(CubeBrush::Put(_))));
    draw(&mut harness, &[pos2(300.0, 300.0), pos2(640.0, 300.0)]);
    let all = cells(editor(&harness));
    let [first, last] = [all[0].0, all[all.len() - 1].0];
    assert_eq!(all.len() as i32, last[0] - first[0] + 1, "one in each cell");
    assert!(all.len() >= 7 && all.iter().all(|(cell, _)| cell[1] == first[1]));
    // Over them again, nothing changes.
    draw(&mut harness, &[pos2(300.0, 300.0), pos2(640.0, 300.0)]);
    assert_eq!(cells(editor(&harness)), all);
    // The eraser, and each stroke is undone alone.
    take(&mut harness, "Eraser");
    draw(&mut harness, &[pos2(300.0, 300.0), pos2(400.0, 300.0)]);
    let left = cells(editor(&harness)).len();
    assert!(left < all.len() && left > 0);
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(editor(&harness).cube_brush(), None);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    harness.run();
    assert_eq!(cells(editor(&harness)), all);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    harness.run();
    assert!(cells(editor(&harness)).is_empty());
}

#[test]
fn r_turns_the_brush_and_what_is_selected() {
    let mut harness = open();
    take(&mut harness, "Piston");
    harness.key_press(Key::R);
    harness.run();
    draw(&mut harness, &[pos2(400.0, 300.0)]);
    let way = |harness: &AppHarness| cells(editor(harness))[0].1.way;
    assert_eq!(way(&harness), Way::Right.turned());
    harness.key_press(Key::Escape);
    harness.run();
    let id = editor(&harness).diagram().shapes()[0].id;
    harness.state_mut().editor_mut().select([id]);
    harness.run();
    harness.key_press(Key::R);
    harness.run();
    assert_eq!(way(&harness), Way::Right.turned().turned());
}

#[test]
fn the_keyboard_puts_them_without_a_brush() {
    let mut harness = open();
    for _ in 0..2 {
        harness.get_all_by_label("Lamp").next().unwrap().focus();
        harness.run();
        harness.key_press(Key::Enter);
        harness.run();
    }
    assert_eq!(editor(&harness).cube_brush(), None);
    let all = cells(editor(&harness));
    assert_eq!(all.len(), 2);
    assert_ne!(all[0].0, all[1].0, "each one in its cell");
}

#[test]
fn a_cube_stays_in_the_cells_when_it_is_moved() {
    let mut state = EditorState::default();
    let id = state.add_cube(Cube::new(CubeKind::Lamp), pos2(100.0, 100.0));
    let frame = |state: &EditorState| state.diagram().shape(id).unwrap().frame;
    let was = frame(&state);
    state.start_move(was.center());
    state.drag_to(was.center() + egui::vec2(61.0, 30.0), false, false);
    state.finish_gesture(was.center() + egui::vec2(61.0, 30.0), None);
    let by = frame(&state).min - was.min;
    assert_eq!(by, egui::vec2(YuragiCanvas::CUBE, YuragiCanvas::CUBE));
}

#[test]
fn a_cube_goes_to_a_file_and_back() {
    let mut state = EditorState::default();
    let mut cube = Cube::new(CubeKind::Repeater);
    (cube.delay, cube.way) = (3, Way::Up);
    state.add_cube(cube, pos2(0.0, 0.0));
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.yuragi");
    let repository = FileDiagramRepository::new(None);
    repository.save(&path, state.diagram()).unwrap();
    let back = repository.open(&path).unwrap();
    assert_eq!(&back, state.diagram());
    let is_cube = |shape: &std::sync::Arc<Shape>| shape.kind == ShapeKind::Cube;
    assert!(back.shapes().iter().all(is_cube));
}

#[test]
fn the_panel_of_a_block_only_has_what_it_uses() {
    let mut harness = open();
    let cube = Cube::new(CubeKind::Note);
    harness.state_mut().editor_mut().add_cube(cube, pos2(0.0, 0.0));
    harness.run();
    assert!(harness.query_all_by_label_contains("Note (half").count() > 0);
    for label in ["Width", "X", "Color", "Texture"] {
        assert!(harness.query_by_label(label).is_none(), "{label}");
    }
}

/// Whatever is done with them, each one is in a cell with its size.
#[test]
fn the_cubes_are_always_in_their_cells() {
    let mut state = EditorState::default();
    state.camera.set_view(Rect::from_min_size(pos2(3.0, 5.0), vec2(907.0, 611.0)));
    let is_right = |state: &EditorState, what: &str| {
        for shape in state.diagram().shapes() {
            let frame = Rect::from_min_size(corner_of(cell_at(shape.frame.min)), Cube::size());
            assert_eq!(shape.frame, frame, "{what}");
        }
        assert!(cells(state).windows(2).all(|pair| pair[0].0 != pair[1].0), "{what}: one each");
    };
    state.use_widget(&Example::Clock.content(AppLanguage::Spanish.texts()));
    is_right(&state, "a widget");
    let was = state.diagram().shapes()[0].frame.min;
    state.nudge(vec2(8.0, 0.0));
    assert_eq!(state.diagram().shapes()[0].frame.min - was, vec2(YuragiCanvas::CUBE, 0.0));
    is_right(&state, "the arrow keys");
    let id = state.diagram().shapes()[0].id;
    state.ungroup_selection();
    state.set_frame(id, Rect::from_min_size(pos2(1000.0, 3.0), vec2(300.0, 20.0)));
    is_right(&state, "another size");
    state.select([id]);
    state.duplicate_selection();
    assert_ne!(state.diagram().shape(id).unwrap().frame, state.single_shape().unwrap().frame);
    is_right(&state, "a copy");
}
