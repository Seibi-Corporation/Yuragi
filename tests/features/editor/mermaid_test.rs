//! The diagram as a text of Mermaid, that is read again as the same one.

use egui::{Key, Modifiers, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    ConnectorLook, Diagram, EditorState, Example, LineStyle, Mermaid, ShapeKind, TextKind, Tip,
};

use crate::helpers::Scene;
use crate::helpers::lane_scenes::draw_lanes;
use crate::helpers::sample_uml::{draw_uml, joined};

fn again(code: &str) -> Diagram {
    let kind = TextKind::of(code).expect("a known kind");
    kind.read(code).unwrap_or_else(|problem| panic!("{problem:?} in {code}"))
}

/// The pairs of words that a line joins, in order.
fn pairs(diagram: &Diagram) -> Vec<(String, String, String)> {
    let words = |id| diagram.shape(id).unwrap().text.clone();
    let all = diagram.connectors().iter();
    let mut all: Vec<_> =
        all.map(|one| (words(one.from), words(one.to), one.look.words.clone())).collect();
    all.sort();
    all
}

/// The steps with their figure, in order.
fn kinds(diagram: &Diagram) -> Vec<(String, ShapeKind)> {
    let is_step = |kind: ShapeKind| !kind.is_lane() && kind != ShapeKind::Package;
    let steps = diagram.shapes().iter().filter(|shape| is_step(shape.kind));
    let mut kinds: Vec<_> = steps.map(|one| (one.text.clone(), one.kind)).collect();
    kinds.sort_by(|a, b| a.0.cmp(&b.0));
    kinds
}

#[test]
fn a_flow_comes_back_the_same() {
    let mut state = EditorState::default();
    draw_lanes(&mut state);
    let code = Mermaid::write(state.diagram()).unwrap();
    assert!(code.starts_with("flowchart"), "{code}");
    let read = again(&code);
    assert_eq!(pairs(&read), pairs(state.diagram()));
    assert_eq!(kinds(&read), kinds(state.diagram()));
    for lane in ["Cliente", "Caja", "Almacén"] {
        assert!(read.shapes().iter().any(|one| one.text == lane), "{code}");
    }
}

#[test]
fn the_strange_signs_and_the_lines_come_back() {
    let mut state = EditorState::default();
    let words = ["a \"b\" <c> & d", "one\ntwo; three", "#quot; [x] {y} |z|"];
    let ids = [0.0, 200.0, 400.0].map(|y| state.add_shape(ShapeKind::Rectangle, pos2(0.0, y)));
    for (id, words) in ids.into_iter().zip(words) {
        state.start_text(id, Some(words.to_owned()));
        state.finish_text(0.0);
    }
    state.select([ids[0]]);
    state.set_swatch(YuragiSwatch::Blue);
    for ([from, to], line, start, end) in [
        ([ids[0], ids[1]], LineStyle::Dashed, Tip::None, Tip::Arrow),
        ([ids[1], ids[2]], LineStyle::Thick, Tip::Circle, Tip::Cross),
        ([ids[2], ids[0]], LineStyle::Solid, Tip::None, Tip::None),
    ] {
        let words = "x or y".to_owned();
        let look = ConnectorLook { line, start, end: Some(end), words, ..ConnectorLook::default() };
        joined(&mut state, from, to, look);
    }
    let code = Mermaid::write(state.diagram()).unwrap();
    assert!(code.contains("style n"), "{code}");
    let read = again(&code);
    assert_eq!(pairs(&read), pairs(state.diagram()), "{code}");
    for one in state.diagram().connectors() {
        let mut all = read.connectors().iter();
        let is_there =
            all.any(|other| other.look.line == one.look.line && other.tips() == one.tips());
        assert!(is_there, "{:?} in {code}", one.look);
    }
}

#[test]
fn some_classes_come_back() {
    let text = "classDiagram\nclass Animal {\n<<abstract>>\n+name: String\n+eat()\n}\n\
                Animal <|-- Dog : is\nDog \"1\" *-- \"2\" Ear";
    let first = again(text);
    let code = Mermaid::write(&first).unwrap();
    assert!(code.starts_with("classDiagram"), "{code}");
    assert_eq!(pairs(&again(&code)), pairs(&first), "{code}");
    let mut state = EditorState::default();
    draw_uml(&mut state);
    again(&Mermaid::write(state.diagram()).unwrap());
}

#[test]
fn every_example_is_a_text_that_is_read() {
    for example in Example::ALL {
        let diagram = example.content(AppLanguage::Spanish.texts());
        if let Some(code) = Mermaid::write(&diagram) {
            again(&code);
        }
    }
    assert_eq!(Mermaid::write(&Diagram::default()), None);
}

#[test]
fn what_is_private_stays() {
    let mut state = EditorState::default();
    let id = state.add_shape(ShapeKind::Note, pos2(0.0, 0.0));
    state.start_text(id, Some("secreto".to_owned()));
    state.finish_text(0.0);
    state.add_shape(ShapeKind::Rectangle, pos2(300.0, 0.0));
    state.select([id]);
    state.set_private(true);
    assert!(!Mermaid::write(state.diagram()).unwrap().contains("secreto"));
}

#[test]
fn a_key_copies_it_and_says_so() {
    let mut harness = Scene::default().open_lanes();
    harness.key_press_modifiers(Modifiers::ALT, Key::M);
    harness.run();
    let said = AppLanguage::English.texts().reading_copied;
    assert!(
        harness.query_all_by_label(said).next().is_some()
            || harness.query_all_by_value(said).next().is_some()
    );
}
