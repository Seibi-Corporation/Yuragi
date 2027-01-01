//! Several things in line, the style of one for the others, and words that are
//! looked for.

use egui::{Event, Key, Modifiers, Rect, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::theme::{YuragiSwatch, YuragiTheme};
use yuragi::features::editor::{Aligning, EditorState, ObjectId, Seeking, ShapeKind};

use crate::helpers::Scene;

fn frame(state: &EditorState, id: ObjectId) -> Rect {
    state.diagram().shape(id).unwrap().frame
}

fn some(places: &[(f32, f32)]) -> (EditorState, Vec<ObjectId>) {
    let mut state = EditorState::default();
    let add = |(x, y): &(f32, f32)| state.add_shape(ShapeKind::Rectangle, pos2(*x, *y));
    let ids: Vec<_> = places.iter().map(add).collect();
    state.select(ids.clone());
    (state, ids)
}

#[test]
fn each_side_puts_all_in_line() {
    let side = |aligning: Aligning, frame: Rect| match aligning {
        Aligning::Left => frame.left(),
        Aligning::Center => frame.center().x,
        Aligning::Right => frame.right(),
        Aligning::Top => frame.top(),
        Aligning::Middle => frame.center().y,
        _ => frame.bottom(),
    };
    for aligning in Aligning::SIDES {
        let (mut state, ids) = some(&[(0.0, 0.0), (300.0, 120.0), (700.0, 480.0)]);
        state.align(aligning);
        let first = side(aligning, frame(&state, ids[0]));
        let are_even =
            ids.iter().all(|id| (side(aligning, frame(&state, *id)) - first).abs() < 0.1);
        assert!(are_even, "{aligning:?}");
        state.undo();
        assert!((frame(&state, ids[2]).center().x - 700.0).abs() < 12.1);
    }
}

#[test]
fn the_gaps_are_the_same_and_the_ends_stay() {
    let (mut state, ids) = some(&[(0.0, 0.0), (900.0, 0.0), (200.0, 0.0)]);
    let ends = [ids[0], ids[1]].map(|id| frame(&state, id));
    state.align(Aligning::Across);
    assert_eq!([ids[0], ids[1]].map(|id| frame(&state, id)), ends);
    let middle = frame(&state, ids[2]);
    let gaps = [middle.left() - ends[0].right(), ends[1].left() - middle.right()];
    assert!((gaps[0] - gaps[1]).abs() < 0.1, "{gaps:?}");
}

#[test]
fn a_group_goes_as_one() {
    let (mut state, ids) = some(&[(0.0, 0.0), (200.0, 60.0), (600.0, 480.0)]);
    state.select([ids[0], ids[1]]);
    state.group_selection();
    let apart = frame(&state, ids[1]).min - frame(&state, ids[0]).min;
    state.select(ids.clone());
    assert_eq!(state.unit_count(), 2);
    state.align(Aligning::Bottom);
    assert_eq!(frame(&state, ids[1]).min - frame(&state, ids[0]).min, apart);
    assert!((frame(&state, ids[1]).bottom() - frame(&state, ids[2]).bottom()).abs() < 0.1);
    // Alone, what it has can be put in line too.
    state.select([ids[0], ids[1]]);
    assert_eq!(state.unit_count(), 2);
}

#[test]
fn all_get_the_size_of_the_first() {
    let (mut state, ids) = some(&[(0.0, 0.0), (300.0, 0.0)]);
    state.set_frame(ids[1], Rect::from_min_size(pos2(300.0, 0.0), vec2(40.0, 200.0)));
    let center = frame(&state, ids[1]).center();
    state.same_size();
    assert_eq!(frame(&state, ids[1]).size(), frame(&state, ids[0]).size());
    assert_eq!(frame(&state, ids[1]).center(), center);
}

#[test]
fn a_style_goes_to_others_and_nothing_else_does() {
    let (mut state, ids) = some(&[(0.0, 0.0), (300.0, 0.0), (600.0, 0.0)]);
    state.select([ids[0]]);
    state.set_swatch(YuragiSwatch::Green);
    state.repaint(YuragiTheme::Light, |paint| paint.fill = Some([1, 2, 3, 255]));
    state.copy_look();
    let before = frame(&state, ids[1]);
    state.select([ids[1]]);
    state.paste_look();
    let paint = |state: &EditorState, id| {
        state.diagram().shape(id).unwrap().drawing.as_ref().and_then(|one| one.paint())
    };
    assert_eq!(paint(&state, ids[1]), paint(&state, ids[0]));
    assert_eq!(frame(&state, ids[1]), before);
    // One of the palette takes the own colors away.
    state.select([ids[2]]);
    state.copy_look();
    state.select([ids[1]]);
    state.paste_look();
    assert_eq!(paint(&state, ids[1]), None);
}

#[test]
fn words_are_found_without_accents_and_changed_as_they_are() {
    let replaced = |text, words, with| Seeking::replaced(text, words, with);
    assert_eq!(
        replaced("La Válvula y la valvula", "valvula", "bomba").unwrap(),
        "La bomba y la bomba"
    );
    assert_eq!(replaced("aaaa", "aa", "b").unwrap(), "bb");
    assert_eq!(replaced("señal ñ", "Ñ", "n").unwrap(), "senal n");
    assert_eq!(replaced("nada", "", "x"), None);
    assert_eq!(replaced("nada", "nadar", "x"), None);
    assert_eq!(replaced("fin", "fin", "").unwrap(), "");
}

/// Two pages that talk of pumps.
fn pumps() -> EditorState {
    let (mut state, ids) = some(&[(0.0, 300.0), (0.0, 0.0)]);
    let write = |state: &mut EditorState, id, words: &str| {
        state.start_text(id, Some(words.to_owned()));
        state.finish_text(20.0);
    };
    write(&mut state, ids[0], "Bomba 2");
    write(&mut state, ids[1], "Bomba 1");
    state.add_page();
    let other = state.add_shape(ShapeKind::Ellipse, pos2(0.0, 0.0));
    write(&mut state, other, "la bomba");
    state.turn_to(0);
    state
}

fn words(state: &EditorState) -> Vec<String> {
    let contents = state.diagram().contents();
    let all = contents.iter().flat_map(|(_, page)| page.shapes());
    all.map(|shape| shape.text.clone()).collect()
}

#[test]
fn what_is_looked_for_is_seen_in_its_page() {
    let mut state = pumps();
    state.start_seeking();
    state.seeker_mut().unwrap().words = "bomba".into();
    let mut seen = Vec::new();
    for _ in 0..4 {
        state.seek_next(false);
        seen.push((state.diagram().page(), state.single_shape().unwrap().text.clone()));
    }
    let told: Vec<_> = seen.iter().map(|(page, text)| (*page, text.as_str())).collect();
    assert_eq!(told, [(0, "Bomba 1"), (0, "Bomba 2"), (1, "la bomba"), (0, "Bomba 1")]);
    state.seek_next(true);
    assert_eq!(state.diagram().page(), 1);
}

#[test]
fn all_of_them_change_in_one_step() {
    let mut state = pumps();
    state.start_seeking();
    let seeker = state.seeker_mut().unwrap();
    (seeker.words, seeker.with) = ("bomba".into(), "Válvula".into());
    assert_eq!(state.replace_all(), 3);
    assert_eq!(words(&state), ["Válvula 2", "Válvula 1", "la Válvula"]);
    assert_eq!(state.diagram().page(), 0);
    state.undo();
    assert_eq!(words(&state), ["Bomba 2", "Bomba 1", "la bomba"]);
    // One by one, only the one that is seen.
    state.replace_one();
    assert_eq!(words(&state), ["Bomba 2", "Bomba 1", "la bomba"], "first it is seen");
    state.replace_one();
    assert_eq!(words(&state), ["Bomba 2", "Válvula 1", "la bomba"]);
    state.replace_one();
    assert_eq!(words(&state), ["Válvula 2", "Válvula 1", "la bomba"]);
    state.replace_one();
    assert_eq!(words(&state), ["Válvula 2", "Válvula 1", "la Válvula"]);
}

#[test]
fn the_bar_is_used_with_the_keyboard() {
    let mut harness = Scene::default().open_sample();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::F);
    harness.run();
    harness.input_mut().events.push(Event::Text("lamp".into()));
    harness.run();
    harness.get_by_label("Places: 1");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().editor().single_shape().unwrap().text, "Lamp");
    harness.get_by_label("1 of 1");
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().editor().seeker().is_none());
    assert!(harness.state().editor().single_shape().is_some(), "only the bar goes");
}
