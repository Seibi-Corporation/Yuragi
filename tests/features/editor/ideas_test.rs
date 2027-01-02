//! Mind maps: how they put themselves in order, and their keys.

use egui::accesskit::Role;
use egui::{Key, Modifiers, Pos2, Rect, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Diagram, DiagramFile, EditorState, IdeaSide, Ideas, ObjectId, Side,
};

use crate::helpers::idea_scenes::{draw_map, type_words};
use crate::helpers::{AppHarness, Scene};

fn words(state: &EditorState, id: ObjectId) -> &str {
    &state.diagram().shape(id).unwrap().text
}

fn start() -> EditorState {
    let mut state = EditorState::default();
    state.set_view(Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 800.0)));
    state
}

fn nothing_overlaps(diagram: &Diagram) {
    let shapes = diagram.shapes();
    for (index, one) in shapes.iter().enumerate() {
        for other in &shapes[index + 1..] {
            assert!(!one.frame.shrink(1.0).intersects(other.frame), "{} {}", one.text, other.text);
        }
    }
}

#[test]
fn a_map_fills_both_sides_and_nothing_overlaps() {
    let mut state = start();
    let first = draw_map(&mut state);
    let ideas = state.ideas();
    let [left, right] =
        [IdeaSide::Left, IdeaSide::Right].map(|side| ideas.children(first, Some(side)).len());
    assert_eq!((left, right), (2, 2));
    nothing_overlaps(state.diagram());
    // Each branch is in the middle of what comes from it.
    let frame = |id| state.diagram().shape(id).unwrap().frame;
    let one = ideas.children(first, Some(IdeaSide::Right))[0];
    let below = ideas.children(one, None);
    assert_eq!(below.len(), 2);
    let middle = (frame(below[0]).top() + frame(below[1]).bottom()) / 2.0;
    assert!((frame(one).center().y - middle).abs() < 0.5);
    // To put it in order again changes nothing.
    let mut again = state.diagram().clone();
    Ideas::arrange(&mut again);
    assert_eq!(&again, state.diagram());
}

#[test]
fn one_beside_goes_right_after() {
    let mut state = start();
    let first = draw_map(&mut state);
    let right = state.ideas().children(first, Some(IdeaSide::Right));
    let new = state.add_beside(right[0], false).unwrap();
    state.draft_mut().unwrap().text = "Nueva".to_owned();
    state.finish_idea(vec2(80.0, 36.0));
    let order = state.ideas().children(first, Some(IdeaSide::Right));
    assert_eq!(order, [right[0], new, right[1]]);
    state.reorder_idea(new, true);
    assert_eq!(state.ideas().children(first, Some(IdeaSide::Right)), [new, right[0], right[1]]);
    // The idea and its words are one step.
    state.undo();
    state.undo();
    assert!(state.diagram().shape(new).is_none());
    nothing_overlaps(state.diagram());
}

#[test]
fn an_idea_goes_with_its_branches() {
    let mut state = start();
    let first = draw_map(&mut state);
    let right = state.ideas().children(first, Some(IdeaSide::Right));
    let left = state.ideas().children(first, Some(IdeaSide::Left));
    let frame = |state: &EditorState, id| state.diagram().shape(id).unwrap().frame;
    // Dropped over another one, it comes from it.
    let count = state.diagram().shapes().len();
    state.select([right[0]]);
    let from = frame(&state, right[0]).center();
    let goal = frame(&state, left[0]).center();
    state.start_move(from);
    state.drag_to(goal, true, false);
    state.finish_gesture(goal, None);
    let ideas = state.ideas();
    assert_eq!(ideas.parent(right[0]), Some(left[0]));
    assert_eq!(state.diagram().shapes().len(), count);
    let color = |id| state.diagram().shape(id).unwrap().swatch;
    for one in ideas.with_branches(&[right[0]]) {
        assert_eq!(color(one), color(left[0]));
        assert!(frame(&state, one).right() < frame(&state, first).left());
    }
    nothing_overlaps(state.diagram());
    // It leaves with what comes from it.
    state.select([left[0]]);
    state.delete_selection();
    assert!(state.diagram().shape(right[0]).is_none());
}

#[test]
fn to_the_other_side_it_only_has_to_be_dragged() {
    let mut state = start();
    let first = draw_map(&mut state);
    let right = state.ideas().children(first, Some(IdeaSide::Right));
    state.select([right[0]]);
    let goal = state.diagram().shape(first).unwrap().frame.left_top() - vec2(90.0, 160.0);
    let from = state.diagram().shape(right[0]).unwrap().frame.center();
    state.start_move(from);
    state.drag_to(goal, true, false);
    state.finish_gesture(goal, None);
    let ideas = state.ideas();
    assert_eq!(ideas.side(right[0]), IdeaSide::Left);
    for one in ideas.with_branches(&[right[0]]) {
        assert_eq!(ideas.side(one), IdeaSide::Left);
    }
    nothing_overlaps(state.diagram());
}

#[test]
fn the_file_keeps_the_map() {
    let mut state = start();
    draw_map(&mut state);
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let back = serde_json::from_str::<DiagramFile>(&text).unwrap().into_draft().unwrap().diagram;
    assert_eq!(Ideas::of(&back).places(), state.ideas().places());
    assert!(!state.ideas().places().is_empty());
}

#[test]
fn ideas_in_a_circle_are_only_shapes() {
    let mut state = start();
    let one = state.add_map("a");
    let two = state.add_branch(one, None).unwrap();
    state.draft_mut().unwrap().text = "b".to_owned();
    state.finish_idea(vec2(80.0, 36.0));
    state.select([two, one]);
    state.connect_selection();
    assert!(!state.ideas().has(one));
    state.nudge(vec2(10.0, 0.0));
    assert!(state.walk_ideas(one, Side::Right).is_none());
}

fn press(harness: &mut AppHarness, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run();
}

#[test]
fn a_map_is_made_with_the_keyboard_alone() {
    let mut harness = Scene::default().open_editor();
    press(&mut harness, Modifiers::COMMAND | Modifiers::SHIFT, Key::I);
    let editor = harness.state().editor();
    let first = editor.single_idea().unwrap();
    // What is typed takes the place of its words.
    type_words(&mut harness, "Viaje");
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(words(harness.state().editor(), first), "Viaje");
    type_words(&mut harness, "Comida");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    type_words(&mut harness, "Hotel");
    press(&mut harness, Modifiers::NONE, Key::Tab);
    type_words(&mut harness, "Cerca de la playa");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    let editor = harness.state().editor();
    let ideas = editor.ideas();
    let main: Vec<_> = ideas.children(first, None);
    let mut names: Vec<_> = main.iter().map(|id| words(editor, *id)).collect();
    names.sort_unstable();
    assert_eq!(names, ["Comida", "Hotel"]);
    let beach = editor.single_idea().unwrap();
    assert_eq!(words(editor, beach), "Cerca de la playa");
    let hotel = ideas.parent(beach).unwrap();
    assert_eq!(words(editor, hotel), "Hotel");
    nothing_overlaps(editor.diagram());
    // The arrows walk, and do not move anything.
    let before = editor.diagram().clone();
    let inward = if ideas.side(beach) == IdeaSide::Left { Key::ArrowRight } else { Key::ArrowLeft };
    press(&mut harness, Modifiers::NONE, inward);
    assert_eq!(harness.state().editor().single_idea(), Some(hotel));
    press(&mut harness, Modifiers::NONE, inward);
    assert_eq!(harness.state().editor().single_idea(), Some(first));
    assert_eq!(harness.state().editor().diagram(), &before);
    // Escape leaves the map, and then Tab goes on.
    press(&mut harness, Modifiers::NONE, Key::Escape);
    let count = harness.state().editor().diagram().shapes().len();
    press(&mut harness, Modifiers::NONE, Key::Tab);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(harness.state().editor().diagram().shapes().len(), count);
}

#[test]
fn what_is_written_does_not_jump() {
    let mut harness = Scene::default().open_editor();
    press(&mut harness, Modifiers::COMMAND | Modifiers::SHIFT, Key::I);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    type_words(&mut harness, "Comida");
    let editor = harness.state().editor();
    let id = editor.draft().unwrap().id;
    let middle = editor.diagram().shape(id).unwrap().frame.center();
    let middle = editor.camera.to_screen(middle);
    let words = AppLanguage::English.texts().editor_text;
    let field = harness.get_by_role_and_label(Role::MultilineTextInput, words).rect();
    assert!((field.center().y - middle.y).abs() < 1.0, "{field} {middle}");
}

#[test]
fn an_idea_without_words_goes_away() {
    let mut harness = Scene::default().open_editor();
    press(&mut harness, Modifiers::COMMAND | Modifiers::SHIFT, Key::I);
    let first = harness.state().editor().single_idea().unwrap();
    press(&mut harness, Modifiers::NONE, Key::Tab);
    assert_eq!(harness.state().editor().diagram().shapes().len(), 2);
    press(&mut harness, Modifiers::NONE, Key::Enter);
    let editor = harness.state().editor();
    assert_eq!(editor.diagram().shapes().len(), 1);
    assert_eq!(editor.single_idea(), Some(first));
}
