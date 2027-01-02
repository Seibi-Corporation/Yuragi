//! A figure with code: its colors, how it is written, and its files.

use egui::{Key, Modifiers, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::features::editor::{CodeWord, CodeWords, DiagramFile, EditorState, ShapeKind};

use crate::helpers::code_scenes::{CODE, draw_code};
use crate::helpers::{AppHarness, Scene};

fn read(code: &str) -> Vec<Vec<(CodeWord, String)>> {
    let lines = CodeWords::lines(code);
    let pieces = CodeWords::read(&lines);
    for (line, pieces) in lines.iter().zip(&pieces) {
        let all: String = pieces.iter().map(|(_, text)| *text).collect();
        assert_eq!(&all, line, "nothing is lost");
    }
    let own = |line: Vec<(CodeWord, &str)>| {
        line.into_iter().map(|(word, text)| (word, text.to_owned())).collect()
    };
    pieces.into_iter().map(own).collect()
}

fn word(code: &str, text: &str) -> CodeWord {
    let all = read(code).concat();
    all.iter().find(|one| one.1.trim() == text).unwrap_or_else(|| panic!("{text} in {all:?}")).0
}

#[test]
fn each_word_has_its_kind() {
    let code = "let total = Order::new(3.5);";
    assert_eq!(word(code, "let"), CodeWord::Order);
    assert_eq!(word(code, "total"), CodeWord::Plain);
    assert_eq!(word(code, "Order"), CodeWord::Kind);
    assert_eq!(word(code, "3.5"), CodeWord::Value);
    assert_eq!(word("SELECT name FROM people", "FROM"), CodeWord::Order);
    assert_eq!(word("x = 'a b' # its name", "'a b'"), CodeWord::Value);
    assert_eq!(word("x = 'a b' # its name", "# its name"), CodeWord::Note);
    assert_eq!(word(r#"a // b "c""#, r#"// b "c""#), CodeWord::Note);
    assert_eq!(word(r#"say("a \" b") + 1"#, r#""a \" b""#), CodeWord::Value);
    // A color, and not a note.
    assert!(read("#fff").concat().iter().all(|one| one.0 != CodeWord::Note));
}

#[test]
fn what_goes_over_several_lines_keeps_its_kind() {
    let all = read("a /* one\ntwo\nthree */ b");
    assert_eq!(all[1], [(CodeWord::Note, "two".to_owned())]);
    assert_eq!(all[2][0], (CodeWord::Note, "three */".to_owned()));
    assert_eq!(all[2].last().unwrap().0, CodeWord::Plain);
    let all = read("x = \"\"\"\nlet\n\"\"\"\nlet");
    assert_eq!(all[1][0].0, CodeWord::Value);
    assert_eq!(all[3][0].0, CodeWord::Order);
}

#[test]
fn strange_code_never_breaks_it() {
    let strange = ["", "\n\n", "\"", "'", "/*", "é'ñ\"日本", "'''", "a\tb", "\\", "\"\\", "<!-- ñ"];
    for code in strange {
        read(code);
    }
    assert_eq!(CodeWords::lines("\ta"), ["    a"]);
}

#[test]
fn it_goes_in_the_file() {
    let mut state = EditorState::default();
    draw_code(&mut state);
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = serde_json::from_str::<DiagramFile>(&text).unwrap().into_draft().unwrap();
    assert_eq!(&read.diagram, state.diagram());
}

fn write(harness: &mut AppHarness, text: &str) {
    harness.get_by_role(egui::accesskit::Role::MultilineTextInput).type_text(text);
    harness.run();
}

fn press(harness: &mut AppHarness, modifiers: Modifiers, key: Key) {
    harness.key_press_modifiers(modifiers, key);
    harness.run();
}

#[test]
fn enter_starts_a_line_and_escape_keeps_it() {
    let mut harness = Scene::default().open_editor();
    let editor = harness.state_mut().editor_mut();
    let id = editor.add_shape(ShapeKind::Code, pos2(0.0, 0.0));
    editor.start_text(id, Some(String::new()));
    harness.run();
    write(&mut harness, "if a {");
    press(&mut harness, Modifiers::NONE, Key::Enter);
    press(&mut harness, Modifiers::NONE, Key::Tab);
    write(&mut harness, "b");
    press(&mut harness, Modifiers::NONE, Key::Escape);
    let editor = harness.state().editor();
    assert!(editor.draft().is_none());
    assert_eq!(editor.diagram().shape(id).unwrap().text, "if a {\n\tb");
    // With Ctrl, Enter ends too.
    harness.state_mut().editor_mut().start_text(id, Some("one".to_owned()));
    harness.run();
    press(&mut harness, Modifiers::COMMAND, Key::Enter);
    assert_eq!(harness.state().editor().diagram().shape(id).unwrap().text, "one");
}

#[test]
fn the_figure_grows_with_its_code() {
    let mut harness = Scene::default().open_code_writing();
    let shape = harness.state().editor().diagram().shapes()[1].clone();
    let long = format!("{CODE}\n{}", "x".repeat(90));
    harness.state_mut().editor_mut().start_text(shape.id, Some(long));
    harness.run();
    press(&mut harness, Modifiers::NONE, Key::Escape);
    let after = harness.state().editor().diagram().shapes()[1].frame;
    assert!(after.width() > shape.frame.width() && after.min == shape.frame.min, "{after}");
}
