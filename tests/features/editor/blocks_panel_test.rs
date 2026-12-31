use egui::{Key, Modifiers, Pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::{AppLanguage, YuragiTexts};
use yuragi::features::editor::{BlockKind, EditorState, Effect, Event, ObjectId, Script};

use crate::helpers::{AppHarness, Scene};

fn texts() -> &'static YuragiTexts {
    AppLanguage::English.texts()
}

fn editor(harness: &AppHarness) -> &EditorState {
    harness.state().editor()
}

/// All the pieces are in view.
fn open() -> AppHarness {
    Scene { size: vec2(1440.0, 1300.0), ..Scene::default() }.open_blocks()
}

fn script(harness: &AppHarness) -> &Script {
    &editor(harness).diagram().scripts()[0]
}

/// What each piece does, from the top.
fn kinds(harness: &AppHarness) -> Vec<&BlockKind> {
    let mut kinds = Vec::new();
    script(harness).visit(&mut |block| kinds.push(&block.kind));
    kinds
}

/// The center of the row of a piece that is in the script.
fn piece(harness: &AppHarness, id: ObjectId) -> Pos2 {
    let id = egui::Id::unique(("yuragi_object", id.0)).with("piece");
    let rect = harness.ctx.read_response(id).unwrap().rect;
    // On its first word, where there is no field.
    rect.left_center() + vec2(4.0, 0.0)
}

fn drag(harness: &mut AppHarness, from: Pos2, to: Pos2) {
    harness.drag_at(from);
    harness.run_steps(2);
    for part in [0.3, 0.7, 1.0] {
        harness.hover_at(from.lerp(to, part));
        harness.run_steps(2);
    }
    harness.drop_at(to);
    harness.run_steps(2);
}

#[test]
fn a_piece_is_added_with_a_click_and_undone() {
    let mut harness = open();
    let before = kinds(&harness).len();
    harness.get_by_label(&texts().blocks_add(texts().blocks_wait)).click();
    harness.run();
    assert_eq!(kinds(&harness).len(), before + 1);
    assert_eq!(kinds(&harness)[before], &BlockKind::Wait { seconds: 1.0 });
    let new = script(&harness).blocks[before].id;
    assert_eq!(editor(&harness).blocks().chosen, Some(new), "the next one goes after it");
    harness.state_mut().editor_mut().undo();
    assert_eq!(kinds(&harness).len(), before);
}

#[test]
fn a_piece_is_dragged_from_the_palette_and_snaps_first() {
    let mut harness = open();
    let from = harness.get_by_label(&texts().blocks_add(texts().blocks_forever)).rect().center();
    let first = script(&harness).blocks[0].id;
    let to = piece(&harness, first) - vec2(-20.0, 12.0);
    drag(&mut harness, from, to);
    assert!(matches!(kinds(&harness)[0], BlockKind::Forever { .. }), "{:?}", kinds(&harness));
    assert!(editor(&harness).blocks().dragged.is_none());
}

#[test]
fn a_piece_goes_inside_another_and_out_with_the_pointer() {
    let mut harness = open();
    harness.get_by_label(&texts().blocks_add(texts().blocks_forever)).click();
    harness.run();
    let [first, holder] = [0, 1].map(|index| script(&harness).blocks[index].id);
    let to = piece(&harness, holder) + vec2(14.0, 40.0);
    let from = piece(&harness, first);
    drag(&mut harness, from, to);
    let BlockKind::Forever { blocks } = &script(&harness).blocks[0].kind else { panic!("holder") };
    assert_eq!(blocks[0].id, first);
    // Over the canvas, it is taken out.
    let from = piece(&harness, first);
    drag(&mut harness, from, Pos2::new(200.0, 400.0));
    assert_eq!(kinds(&harness).len(), 1);
}

#[test]
fn the_keyboard_moves_copies_and_removes() {
    let mut harness = open();
    harness.get_by_label(&texts().blocks_add(texts().blocks_forever)).click();
    harness.run();
    let first = script(&harness).blocks[0].id;
    let focus = egui::Id::unique(("yuragi_object", first.0)).with("piece");
    harness.ctx.memory_mut(|memory| memory.request_focus(focus));
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    let BlockKind::Forever { blocks } = &script(&harness).blocks[0].kind else { panic!("holder") };
    assert_eq!(blocks[0].id, first, "it went in");
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert_eq!(script(&harness).blocks[1].id, first, "and out by the other side");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::D);
    harness.run();
    assert_eq!(kinds(&harness).len(), 3);
    assert_eq!(editor(&harness).diagram().shapes().len(), 5, "it copied the piece, not the shape");
    harness.key_press(Key::Delete);
    harness.run();
    assert_eq!(kinds(&harness).len(), 2);
    assert_eq!(editor(&harness).diagram().shapes().len(), 5);
}

#[test]
fn a_shape_with_nothing_gets_its_first_event() {
    let mut harness = Scene { size: vec2(1440.0, 1300.0), ..Scene::default() }.open_selected();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::B);
    harness.run();
    assert!(harness.query_by_label(texts().blocks_empty).is_some());
    harness.get_by_label(&texts().blocks_add(texts().blocks_hide)).click();
    harness.run();
    assert_eq!(script(&harness).when, Event::Pressed);
    let source = script(&harness).source;
    assert_eq!(kinds(&harness), [&BlockKind::Do { target: source, effect: Effect::Hide }]);
    harness.get_by_label(&texts().blocks_add(texts().editor_started)).click();
    harness.run();
    assert_eq!(editor(&harness).diagram().scripts().len(), 2);
}

#[test]
fn without_a_shape_it_says_what_to_do() {
    let mut harness = open();
    harness.state_mut().editor_mut().select([]);
    harness.run();
    assert!(harness.query_by_label(texts().blocks_nothing).is_some());
    harness.get_by_label(texts().blocks_close).click();
    harness.run();
    assert!(!editor(&harness).blocks().is_open);
}
