//! The window that draws a text, what is pasted, and the shapes in order.

use egui::{Event, Key, Modifiers, pos2};
use egui_kittest::kittest::Queryable;
use yuragi::features::editor::{Arrange, EditorState, ObjectId, ShapeKind, TextKind, Toward};

use crate::helpers::sample_texts::{ALL, FLOW, LIST};
use crate::helpers::{AppHarness, Scene};

fn drawn(text: &str) -> EditorState {
    let mut state = EditorState::default();
    write(&mut state, text, false);
    state
}

fn write(state: &mut EditorState, text: &str, renews: bool) {
    state.open_text(None);
    let open = state.from_text_mut().unwrap();
    text.clone_into(&mut open.text);
    open.go_on();
    state.use_text(renews);
    assert!(state.from_text().is_none());
}

fn says(state: &EditorState, words: &str) -> ObjectId {
    state.diagram().shapes().iter().find(|shape| shape.text == words).unwrap().id
}

fn paste(harness: &mut AppHarness, text: &str) {
    harness.input_mut().events.push(Event::Paste(text.to_owned()));
    harness.run();
}

#[test]
fn a_change_in_the_text_keeps_who_is_still_there() {
    let mut state = drawn("- Casa\n  - Sala\n  - Cocina");
    let [house, room, kitchen] = ["Casa", "Sala", "Cocina"].map(|words| says(&state, words));
    let other = state.add_shape(ShapeKind::Ellipse, pos2(900.0, 900.0));
    let place = state.diagram().shape(house).unwrap().frame.min;
    write(&mut state, "- Casa\n  - Sala\n    - Mesa\n  - Baño", true);
    assert_eq!((says(&state, "Casa"), says(&state, "Sala")), (house, room));
    assert!(!state.diagram().contains(kitchen) && state.diagram().contains(other));
    assert_eq!(state.diagram().shapes().len(), 5);
    assert_eq!(state.diagram().connectors().len(), 3);
    let now = state.diagram().shape(house).unwrap().frame;
    assert!((now.left() - place.x).abs() < 0.1);
    state.undo();
    assert!(state.diagram().contains(kitchen), "in one step");
    // Without asking to change it, it is another one.
    write(&mut state, "- Casa\n  - Sala\n  - Patio", false);
    assert_eq!(state.diagram().shapes().iter().filter(|one| one.text == "Casa").count(), 2);
}

#[test]
fn the_last_text_comes_back_while_its_drawing_is_there() {
    let mut state = drawn(FLOW);
    state.open_text(None);
    assert_eq!(state.from_text().unwrap().text, FLOW);
    state.close_text();
    state.select_all();
    state.delete_selection();
    state.open_text(None);
    assert_eq!(state.from_text().unwrap().text, "");
}

#[test]
fn a_half_written_text_still_shows_the_last_drawing() {
    let mut state = EditorState::default();
    state.open_text(Some(FLOW.to_owned()));
    let open = state.from_text_mut().unwrap();
    let count = open.drawing().shapes().len();
    open.text.push_str("\n  X --");
    open.go_on();
    assert!(open.problem().is_some() && !open.is_ready());
    assert_eq!(open.drawing().shapes().len(), count);
    state.use_text(false);
    assert!(state.diagram().shapes().is_empty(), "nothing goes in with a problem");
}

#[test]
fn what_is_pasted_is_known_and_can_also_be_words() {
    let mut harness = Scene::default().open_editor();
    paste(&mut harness, LIST);
    harness.get_by_label("Insert").click();
    harness.run();
    let editor = harness.state().editor();
    assert!(editor.from_text().is_none());
    assert!(editor.diagram().shapes().len() > 8);

    let mut harness = Scene::default().open_editor();
    paste(&mut harness, LIST);
    harness.get_by_label("Paste as words").click();
    harness.run();
    assert_eq!(harness.state().editor().diagram().shapes().len(), 1);

    let mut harness = Scene::default().open_editor();
    paste(&mut harness, "Una nota cualquiera");
    assert!(harness.state().editor().from_text().is_none());
}

#[test]
fn the_window_works_with_only_the_keyboard() {
    let mut harness = Scene::default().open_editor();
    let keys = Modifiers { shift: true, ..Modifiers::COMMAND };
    harness.key_press_modifiers(keys, Key::D);
    harness.run();
    assert!(harness.state().editor().from_text().is_some());
    harness.input_mut().events.push(Event::Text("- Uno\n  - Dos\n  - Tres".into()));
    harness.run();
    harness.get_by_label("3 shapes, 2 connectors");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    harness.run();
    assert_eq!(harness.state().editor().diagram().shapes().len(), 3);
    harness.key_press_modifiers(keys, Key::D);
    harness.run();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().editor().from_text().is_none());
}

#[test]
fn every_example_is_right() {
    let mut harness = Scene::default().open_editor();
    for kind in TextKind::ALL {
        let editor = harness.state_mut().editor_mut();
        editor.open_text(None);
        editor.from_text_mut().unwrap().kind = Some(kind);
        harness.run();
        harness.get_by_label("Show an example").click();
        harness.run();
        let open = harness.state().editor().from_text().unwrap();
        assert!(open.is_ready(), "{kind:?}: {open:?}");
        assert_eq!(TextKind::of(&open.text), Some(kind));
        harness.state_mut().editor_mut().close_text();
        harness.run();
    }
}

#[test]
fn everything_goes_in_order_and_back() {
    let mut state = drawn(FLOW);
    let ids: Vec<_> = state.diagram().shapes().iter().map(|shape| shape.id).collect();
    state.select([]);
    let before = state.diagram().clone();
    for way in Arrange::ALL {
        state.arrange_way = way;
        state.arrange();
        // What is in a package goes with it, and nothing covers anything.
        let house = state.diagram().shapes().iter().find(|one| one.kind == ShapeKind::Package);
        let house = house.unwrap().frame;
        let inside =
            |words| house.contains_rect(state.diagram().shape(says(&state, words)).unwrap().frame);
        assert!(inside("Empacar") && inside("Etiqueta") && !inside("Pedir más"), "{way:?}");
        let out = |id: &&ObjectId| {
            let frame = state.diagram().shape(**id).unwrap().frame;
            !house.contains_rect(frame)
        };
        let out: Vec<_> = ids.iter().filter(out).collect();
        for (index, one) in out.iter().enumerate() {
            for other in &out[index + 1..] {
                let [one, other] =
                    [one, other].map(|id| state.diagram().shape(**id).unwrap().frame);
                assert!(!one.shrink(1.0).intersects(other.shrink(1.0)), "{way:?}");
            }
        }
        state.undo();
        assert_eq!(state.diagram(), &before, "{way:?} in one step");
    }
}

#[test]
fn only_the_selection_goes_in_order() {
    let mut state = EditorState::default();
    let ids = [0.0, 30.0, 500.0].map(|x| state.add_shape(ShapeKind::Rectangle, pos2(x, 0.0)));
    let still = state.diagram().shape(ids[2]).unwrap().frame;
    state.select([ids[0], ids[1]]);
    state.arrange_way = Arrange::Flow(Toward::Right);
    state.arrange();
    assert_eq!(state.diagram().shape(ids[2]).unwrap().frame, still);
    let [one, two] = [ids[0], ids[1]].map(|id| state.diagram().shape(id).unwrap().frame);
    assert!(!one.intersects(two));
    // Again it changes nothing.
    let once = state.diagram().clone();
    state.arrange();
    assert_eq!(state.diagram(), &once);
}

#[test]
fn a_sequence_is_not_taken_apart() {
    let (_, text) = ALL.into_iter().find(|(kind, _)| *kind == TextKind::Sequence).unwrap();
    let state = drawn(text);
    let ids: Vec<_> = state.diagram().shapes().iter().map(|shape| shape.id).collect();
    let moves = Arrange::Circle.moves(state.diagram(), &ids);
    let first = moves[0].1;
    assert!(moves.iter().all(|(_, by)| (*by - first).length() < 0.1));
}
