//! Layers that are seen or not, and things that cannot be changed.

use egui::{Key, Modifiers, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Diagram, DiagramFile, EditorState, ObjectId, PanelKind, Player, ShapeKind,
};

use crate::helpers::Scene;

/// Three shapes in a row, joined, and each one in its layer.
fn three() -> (EditorState, [ObjectId; 3], [u32; 3]) {
    let mut state = EditorState::default();
    let mut ids = Vec::new();
    let mut layers = vec![0];
    for place in 0..3_u8 {
        if place > 0 {
            state.add_layer();
            layers.push(state.layer());
        }
        ids.push(state.add_shape(ShapeKind::Rectangle, pos2(f32::from(place) * 300.0, 0.0)));
    }
    for pair in ids.windows(2) {
        state.select([pair[0], pair[1]]);
        state.connect_selection();
    }
    state.select([]);
    (state, [ids[0], ids[1], ids[2]], [layers[0], layers[1], layers[2]])
}

fn order(state: &EditorState) -> Vec<ObjectId> {
    state.diagram().shapes().iter().map(|shape| shape.id).collect()
}

fn kept(diagram: &Diagram) -> Diagram {
    let text = serde_json::to_string(&DiagramFile::from_diagram(diagram)).unwrap();
    serde_json::from_str::<DiagramFile>(&text).unwrap().into_draft().unwrap().diagram
}

#[test]
fn what_is_new_goes_to_the_layer_in_use_and_never_over_the_next() {
    let (mut state, [a, b, c], [base, ..]) = three();
    assert_eq!(order(&state), [a, b, c]);
    state.use_layer(base);
    let d = state.add_shape(ShapeKind::Ellipse, pos2(900.0, 0.0));
    assert_eq!(order(&state), [a, d, b, c]);
    state.select([a]);
    state.bring_to_front();
    assert_eq!(order(&state), [d, a, b, c], "in front, in its layer");
    state.move_layer(0, 2);
    assert_eq!(order(&state), [b, c, d, a]);
    state.undo();
    assert_eq!(order(&state), [d, a, b, c]);
}

#[test]
fn a_hidden_layer_is_not_there_until_it_is_seen() {
    let (mut state, [a, b, c], [_, middle, _]) = three();
    let before = state.diagram().clone();
    state.select_all();
    state.change_layer(middle, |layer| layer.is_hidden = true);
    assert_eq!(order(&state), [a, c]);
    assert_eq!(state.selection().ids(), [a, c]);
    assert!(state.diagram().connectors().is_empty());
    assert_eq!(state.diagram().count_in(middle), 1);
    assert!(Player::start(state.diagram()).diagram().shape(b).is_none());
    // What is made meanwhile does not take its number.
    let d = state.add_shape(ShapeKind::Ellipse, pos2(900.0, 0.0));
    assert_ne!(d, b);
    state.undo();
    // A file has all of it, and opens with it hidden.
    let back = kept(state.diagram());
    assert_eq!(&back, state.diagram());
    state.change_layer(middle, |layer| layer.is_hidden = false);
    assert_eq!(state.diagram(), &before);
}

#[test]
fn a_line_between_two_hidden_layers_waits_for_both() {
    let (mut state, _, [_, middle, top]) = three();
    for layer in [middle, top] {
        state.change_layer(layer, |layer| layer.is_hidden = true);
    }
    state.change_layer(middle, |layer| layer.is_hidden = false);
    assert_eq!(state.diagram().connectors().len(), 1);
    state.change_layer(top, |layer| layer.is_hidden = false);
    assert_eq!(state.diagram().connectors().len(), 2);
}

#[test]
fn the_things_of_a_layer_that_goes_go_to_another() {
    let (mut state, [a, b, c], [base, middle, top]) = three();
    state.change_layer(middle, |layer| layer.is_hidden = true);
    state.remove_layer(middle);
    assert_eq!(order(&state), [a, b, c]);
    assert_eq!(state.diagram().count_in(base), 2);
    state.remove_layer(base);
    assert_eq!((state.diagram().layers().len(), state.diagram().count_in(top)), (1, 3));
    state.remove_layer(top);
    assert_eq!(state.diagram().layers().len(), 1, "there is always one");
}

#[test]
fn nothing_changes_what_is_locked() {
    let (mut state, [a, b, _], _) = three();
    state.select([a]);
    state.turn_lock();
    let locked = state.diagram().shape(a).unwrap().clone();
    state.select([a, b]);
    let far = state.diagram().shape(b).unwrap().frame;
    state.nudge(vec2(40.0, 0.0));
    state.set_swatch(YuragiSwatch::Green);
    state.start_move(pos2(0.0, 0.0));
    state.drag_to(pos2(90.0, 90.0), true, false);
    state.finish_gesture(pos2(90.0, 90.0), None);
    assert_eq!(state.diagram().shape(a), Some(&locked));
    assert_ne!(state.diagram().shape(b).unwrap().frame, far);
    state.start_text(a, Some("no".into()));
    assert!(state.draft().is_none());
    state.edit_points(a);
    assert!(state.points().is_none());
    state.delete_selection();
    assert!(state.diagram().contains(a) && !state.diagram().contains(b));
    assert_eq!(state.selection().ids(), [a]);
    // Until it is let go.
    state.turn_lock();
    state.delete_selection();
    assert!(!state.diagram().contains(a));
}

#[test]
fn a_locked_layer_lets_the_pointer_through() {
    let (mut state, [a, b, c], [_, middle, _]) = three();
    state.change_layer(middle, |layer| layer.is_locked = true);
    state.select_all();
    assert_eq!(state.selection().ids(), [a, c]);
    state.start_marquee(pos2(-900.0, -900.0), false);
    state.drag_to(pos2(900.0, 900.0), false, false);
    assert_eq!(state.selection().ids(), [a, c]);
    state.finish_gesture(pos2(900.0, 900.0), None);
    assert!(state.diagram().is_locked(b) && !state.diagram().is_locked(a));
    // It can still take what is new, and it stays there.
    state.use_layer(middle);
    let d = state.add_shape(ShapeKind::Ellipse, pos2(600.0, 300.0));
    assert!(state.diagram().is_locked(d));
}

#[test]
fn two_layers_with_the_same_number_are_a_mistake() {
    let (state, ..) = three();
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    assert!(text.contains("\"layers\":[{\"id\":0},{\"id\":1},{\"id\":2}]"), "{text}");
    let wrong = text.replace("{\"id\":2}", "{\"id\":1}");
    assert!(serde_json::from_str::<DiagramFile>(&wrong).unwrap().into_draft().is_err());
}

#[test]
fn the_panel_is_used_with_the_keyboard() {
    let mut harness = Scene::default().open_sample();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::K);
    harness.run();
    assert!(harness.state().editor().shows_layers);
    assert_eq!(
        harness.state().desk().spot(PanelKind::Layers).place,
        harness.state().desk().spot(PanelKind::Selection).place
    );
    for label in ["New layer", "Hide “Layer 1”"] {
        harness.get_by_label(label).focus();
        harness.key_press(Key::Enter);
        harness.run();
    }
    let editor = harness.state().editor();
    assert!(editor.diagram().shapes().is_empty());
    assert_eq!(editor.diagram().count_in(0), 4);
    harness.get_by_label("Show “Layer 1”").click();
    harness.run();
    assert_eq!(harness.state().editor().diagram().shapes().len(), 4);
}
