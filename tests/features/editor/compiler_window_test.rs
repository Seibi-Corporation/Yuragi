//! The compiler as a person uses it.

use egui::{Event, Key, Modifiers, Role};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Chip, ChipKind, CompileStep, Compiled, EditorState, NewObject, ObjectId, PanelGroup,
};

use crate::helpers::Scene;

const EXAMPLE: &str = "show 1";

fn with_processor() -> (EditorState, ObjectId) {
    let mut state = EditorState::default();
    state.add_in_view(&NewObject::Chip(Chip::new(ChipKind::Cpu)));
    let id = state.selection().single().unwrap();
    (state, id)
}

fn code(state: &EditorState, id: ObjectId) -> &str {
    &state.diagram().shape(id).unwrap().code
}

#[test]
fn the_example_is_right_in_each_language() {
    let answers = AppLanguage::ALL.map(|language| {
        let done = Compiled::of(language.texts().compiler_example, 8);
        done.unwrap_or_else(|problem| panic!("{language:?}: {problem:?}")).orders.len()
    });
    assert!(answers.iter().all(|count| *count == answers[0] && *count > 0));
}

#[test]
fn a_program_goes_to_its_processor() {
    let (mut state, id) = with_processor();
    state.open_compiler(Some(id), EXAMPLE);
    state.compiling_mut().unwrap().text = "show 7".into();
    state.compiling_mut().unwrap().go_on();
    state.use_program();
    assert!(state.compiling().is_none());
    assert_eq!(code(&state, id), "show 7");
    assert!(state.diagram().shape(id).unwrap().chip.unwrap().is_easy);
    // It opens again with what it has, and one step takes it back.
    state.open_compiler(Some(id), EXAMPLE);
    assert_eq!(state.compiling().unwrap().text, "show 7");
    state.undo();
    assert!(!state.diagram().shape(id).unwrap().chip.unwrap().is_easy);
}

#[test]
fn without_a_processor_it_comes_with_one() {
    let mut state = EditorState::default();
    state.open_compiler(None, EXAMPLE);
    state.use_program();
    let id = state.selection().single().unwrap();
    assert_eq!(state.diagram().shape(id).unwrap().chip.unwrap().kind, ChipKind::Cpu);
    assert_eq!(code(&state, id), EXAMPLE);
}

#[test]
fn what_is_wrong_is_not_used() {
    let mut state = EditorState::default();
    state.open_compiler(None, EXAMPLE);
    let open = state.compiling_mut().unwrap();
    open.text = "show x".into();
    open.go_on();
    assert!(!open.is_ready() && open.problem().is_some());
    // What was right before stays to look at.
    assert!(!open.done().orders.is_empty());
    state.use_program();
    state.use_tree();
    assert!(state.compiling().is_some() && state.diagram().shapes().is_empty());
}

#[test]
fn the_tree_goes_in_loose_pieces() {
    let mut state = EditorState::default();
    state.open_compiler(None, "x = 2 + 3");
    let count = state.compiling().unwrap().tree().shapes().len();
    state.use_tree();
    assert_eq!(state.diagram().shapes().len(), count);
    assert!(count >= 4 && !state.diagram().connectors().is_empty());
}

#[test]
fn nothing_written_is_lost_between_the_languages() {
    let (mut state, id) = with_processor();
    state.set_code(id, "mov a, 5".into());
    state.set_easy(id, true, EXAMPLE);
    assert_eq!(code(&state, id), EXAMPLE);
    state.set_easy(id, false, EXAMPLE);
    assert_eq!(code(&state, id), "mov a, 5", "the program was not touched");
    state.set_easy(id, true, EXAMPLE);
    state.set_code(id, "show 9".into());
    state.set_easy(id, false, EXAMPLE);
    assert_eq!(code(&state, id), Compiled::of("show 9", 8).unwrap().assembly());
    state.set_easy(id, true, EXAMPLE);
    assert_eq!(code(&state, id), "show 9");
}

#[test]
fn it_is_written_and_used_with_the_keyboard() {
    let mut harness = Scene::default().open_editor();
    harness.state_mut().editor_mut().panel = PanelGroup::Computer;
    harness.run();
    harness.get_by_label("Compiler").click();
    harness.run();
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.run();
    harness.input_mut().events.push(Event::Text("show 1 + 2".into()));
    harness.run();
    harness.get_by_label("3. Orders").click();
    harness.run();
    let open = harness.state().editor().compiling().unwrap();
    assert_eq!((open.step, open.text.as_str()), (CompileStep::Orders, "show 1 + 2"));
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    harness.run();
    let editor = harness.state().editor();
    assert!(editor.compiling().is_none());
    assert_eq!(code(editor, editor.selection().single().unwrap()), "show 1 + 2");
    harness.get_by_label("Open the compiler").click();
    harness.run();
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().editor().compiling().is_none());
}

#[test]
fn the_problem_says_its_line_in_the_language_of_the_person() {
    let harness =
        Scene { language: AppLanguage::Spanish, ..Scene::default() }.open_wrong_compiler();
    let lines = AppLanguage::Spanish.texts().compiler_example.lines().count() + 1;
    harness.get_by_label(&format!("Línea {lines}: nadie ha dicho qué es «total»."));
}

#[test]
fn the_words_are_as_they_were_written() {
    let said = |text: &str| {
        let done = Compiled::of(text, 8).unwrap();
        let words: Vec<_> = done.words.iter().map(|word| word.text.clone()).collect();
        let tree = done.picture();
        let has = |name: &str| tree.shapes().iter().any(|shape| shape.text == name);
        (words.join(" ").trim().to_owned(), has("mientras"), has("while"))
    };
    let spanish = "mientras 0x0f > 20 { muestra 'A' }";
    assert_eq!(said(spanish), (spanish.to_owned(), true, false));
    assert_eq!(said("while 1 { show 2 }"), ("while 1 { show 2 }".to_owned(), false, true));
}

#[test]
fn what_is_seen_moves_with_the_arrows() {
    let mut harness = Scene::default().open_compiler_orders();
    let before = harness.render().unwrap();
    harness.get_by_role(Role::Image).focus();
    harness.run();
    let begins = harness.render().unwrap();
    harness.key_press(Key::ArrowDown);
    harness.run();
    let after = harness.render().unwrap();
    assert!(before != begins, "the ring");
    assert!(begins != after, "the orders");
}
