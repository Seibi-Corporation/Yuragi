//! Formulas in LaTeX: how they are read, drawn, kept and changed.

use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiTheme;
use yuragi::features::editor::{
    Diagram, DiagramFile, DrawingMesh, EditorState, MATH_EXAMPLES, MATH_SIGNS, MathProblem, Recipe,
    ShapeKind, TrickKind, Typesetter,
};

use crate::helpers::Scene;
use crate::helpers::math_scenes::{SQUARES, add_formula};

fn codes(text: &str) -> Vec<char> {
    let drawing = Typesetter::set(text).unwrap();
    let signs = drawing.math().unwrap().signs.iter();
    signs.filter_map(|sign| char::from_u32(sign.code).filter(|sign| *sign != '\0')).collect()
}

fn saved(diagram: &Diagram) -> Diagram {
    let text = serde_json::to_string(&DiagramFile::from_diagram(diagram)).unwrap();
    serde_json::from_str::<DiagramFile>(&text).unwrap().into_draft().unwrap().diagram
}

#[test]
fn each_letter_is_a_sign() {
    assert_eq!(codes("a+b=c"), ['a', '+', 'b', '=', 'c']);
    // An accent goes over its letter, by itself.
    assert_eq!(codes(r"\text{sí ñu}").len(), 6);
    // The line of a fraction is one too.
    let half = Typesetter::set(r"\frac{1}{2}").unwrap();
    assert_eq!(half.math().unwrap().signs.len(), 3);
}

#[test]
fn what_is_drawn_stays_in_its_frame() {
    let drawing = Typesetter::set(SQUARES).unwrap();
    let flat = DrawingMesh::of(&drawing);
    assert_eq!(flat.signs.len(), drawing.math().unwrap().signs.len());
    for at in &flat.corners {
        assert!((-0.001..=1.001).contains(&at.x) && (-0.001..=1.001).contains(&at.y), "{at}");
    }
    let [_, corners, triangles] = *flat.signs.last().unwrap();
    assert_eq!((corners, triangles), (flat.corners.len(), flat.triangles.len()));
}

#[test]
fn only_what_the_text_paints_has_its_color() {
    let drawing = Typesetter::set(r"\textcolor{#ff0000}{a} + b").unwrap();
    let colors: Vec<_> = drawing.math().unwrap().signs.iter().map(|sign| sign.color).collect();
    assert_eq!(colors, [Some([255, 0, 0, 255]), None, None]);
}

#[test]
fn a_wrong_formula_says_why() {
    let why = |text: &str| Typesetter::set(text).unwrap_err();
    assert_eq!(why("  "), MathProblem::Empty);
    assert_eq!(why(r"\raiz{2}"), MathProblem::Unknown(r"\raiz".to_owned()));
    assert_eq!(why(r"\frac{1}{2"), MathProblem::Open);
    assert!(matches!(why("a^1^2"), MathProblem::Near(_)), "{:?}", why("a^1^2"));
    assert_eq!(why(&"x".repeat(9000)), MathProblem::TooMuch);
}

#[test]
fn a_formula_of_another_place_is_known_by_its_ends() {
    assert_eq!(Typesetter::inside("$$ a+b $$"), Some("a+b"));
    assert_eq!(Typesetter::inside(r"\[a\]"), Some("a"));
    assert_eq!(Typesetter::inside("$x$"), Some("x"));
    assert_eq!(Typesetter::inside("$5 and $6"), None);
    assert_eq!(Typesetter::inside("a + b"), None);
    assert!(Typesetter::inside(r"\begin{matrix}a\end{matrix}").is_some());
}

#[test]
fn the_same_signs_find_each_other() {
    let [one, two] =
        ["a^2 + b^2 = c^2", "a^2 = c^2 - b^2"].map(|text| Typesetter::set(text).unwrap());
    let (one, two) = (one.math().unwrap(), two.math().unwrap());
    let pairs = one.shared(two);
    assert!(pairs.iter().all(|(a, b)| one.signs[*a].code == two.signs[*b].code));
    // All but the plus and the minus.
    assert_eq!(pairs.len(), one.signs.len() - 1);
    let mut taken: Vec<_> = pairs.iter().map(|(_, two)| two).collect();
    taken.sort_unstable();
    taken.dedup();
    assert_eq!(taken.len(), pairs.len(), "one is used twice");
}

#[test]
fn a_new_formula_is_written_by_itself() {
    let mut state = EditorState::default();
    let id = add_formula(&mut state, SQUARES);
    let shape = state.diagram().shape(id).unwrap();
    assert_eq!(shape.kind, ShapeKind::Drawing);
    assert_eq!(shape.entrance.unwrap().recipe, Recipe::Trick(TrickKind::Write));
    assert!(!state.stage.is_empty(), "it is not seen being written");
    assert_eq!(saved(state.diagram()).shape(id), Some(shape));
}

#[test]
fn a_formula_changes_and_its_letters_stay_as_large() {
    let mut state = EditorState::default();
    let id = add_formula(&mut state, "a");
    let letter = |state: &EditorState| {
        let shape = state.diagram().shape(id).unwrap();
        shape.frame.height() / shape.math().unwrap().size[1]
    };
    let (was, before) = (letter(&state), state.diagram().clone());
    // Two clicks or typing open it, and not a field of words.
    state.start_text(id, None);
    assert!(state.draft().is_none());
    SQUARES.clone_into(&mut state.math_mut().unwrap().text);
    state.math_mut().unwrap().go_on();
    state.use_math();
    assert_eq!(state.diagram().shapes().len(), 1);
    assert_eq!(state.diagram().shape(id).unwrap().math().unwrap().text, SQUARES);
    assert!((letter(&state) - was).abs() < 0.01);
    state.undo();
    assert_eq!(state.diagram(), &before);
}

#[test]
fn its_points_are_not_pulled_and_its_color_changes() {
    let mut state = EditorState::default();
    let id = add_formula(&mut state, "a");
    state.edit_points(id);
    assert!(state.points().is_none());
    state.repaint(YuragiTheme::Light, |paint| paint.fill = Some([9, 9, 200, 255]));
    let shape = state.diagram().shape(id).unwrap();
    assert!(shape.is_math(), "it forgot what it says");
    assert_eq!(shape.drawing.as_ref().unwrap().paint().unwrap().fill, Some([9, 9, 200, 255]));
}

#[test]
fn a_file_cannot_say_that_it_has_other_signs() {
    let mut state = EditorState::default();
    add_formula(&mut state, "a+b");
    let file = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let wrong = file.replacen(r#""contours":2"#, r#""contours":7"#, 1);
    assert_ne!(file, wrong);
    let read = serde_json::from_str::<DiagramFile>(&wrong);
    assert!(read.is_err() || read.unwrap().into_draft().is_err());
}

#[test]
fn a_formula_that_is_pasted_is_drawn() {
    let mut harness = Scene::default().open_editor();
    let count = harness.state().editor().diagram().shapes().len();
    harness.event(Event::Paste(r"$$\frac{1}{2}$$".to_owned()));
    harness.run();
    let editor = harness.state().editor();
    assert_eq!(editor.diagram().shapes().len(), count + 1);
    assert!(editor.single_shape().unwrap().is_math());
}

#[test]
fn a_formula_is_made_with_the_buttons() {
    let mut harness = Scene::default().open_editor();
    let texts = AppLanguage::English.texts();
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::M);
    harness.run();
    let text = |harness: &crate::helpers::AppHarness| {
        harness.state().editor().math().unwrap().text.clone()
    };
    harness.get_by_label(texts.math_fraction).click();
    harness.run();
    assert_eq!(text(&harness), r"\frac{a}{b}");
    // What goes in the first place is selected, to write over it.
    harness.event(Event::Text("x".to_owned()));
    harness.run();
    assert_eq!(text(&harness), r"\frac{x}{b}");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    harness.run();
    assert!(harness.state().editor().math().is_none());
    assert!(harness.state().editor().single_shape().unwrap().is_math());
}

#[test]
fn every_part_of_a_sign_is_drawn() {
    // A brace is made of pieces that do not say that they close.
    let [with, without] = [r"\underbrace{a}", "a"].map(|text| {
        let drawing = Typesetter::set(text).unwrap();
        drawing.math().unwrap().signs.len()
    });
    assert!(with > without);
}

#[test]
fn every_button_writes_something_that_is_right() {
    for text in MATH_EXAMPLES {
        assert!(Typesetter::set(text).is_ok(), "{text}");
    }
    for [written, seen] in MATH_SIGNS {
        assert!(Typesetter::set(seen).is_ok(), "{seen}");
        let after = ["x", written].concat();
        assert!(Typesetter::set(&after).is_ok(), "{after}");
    }
}

#[test]
fn it_stays_in_the_middle_of_what_is_seen() {
    let mut harness = Scene { size: egui::vec2(1440.0, 900.0), ..Scene::default() }.open_editor();
    for text in ["a", SQUARES, MATH_EXAMPLES[5]] {
        let editor = harness.state_mut().editor_mut();
        editor.open_math();
        text.clone_into(&mut editor.math_mut().unwrap().text);
        editor.math_mut().unwrap().go_on();
        editor.use_math();
        // The panel of what is selected opens, and takes a part of the view.
        harness.run();
        let editor = harness.state().editor();
        let frame = editor.camera.rect_to_screen(editor.single_shape().unwrap().frame);
        let view = editor.camera.view();
        assert!(frame.center().distance(view.center()) < 1.0, "{frame} in {view}");
        assert!(view.contains_rect(frame), "{text}");
    }
}
