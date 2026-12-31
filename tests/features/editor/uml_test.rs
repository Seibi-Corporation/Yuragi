//! The figures of UML, and the looks of the connectors.

use egui::{Rect, pos2, vec2};
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Connector, ConnectorLook, ConnectorRoute, DiagramFile, EditorState, Lanes, LinePath, LineStyle,
    LineWay, ObjectId, Outline, Sections, Shape, ShapeKind, Tip,
};

use crate::helpers::sample_uml::{draw_uml, joined};

fn two() -> (EditorState, [ObjectId; 2]) {
    let mut state = EditorState::default();
    let ids = [0.0, 400.0].map(|x| state.add_shape(ShapeKind::Rectangle, pos2(x, 0.0)));
    (state, ids)
}

fn connector(state: &EditorState, id: ObjectId) -> &Connector {
    state.diagram().connectors().iter().find(|one| one.id == id).unwrap()
}

fn route(state: &EditorState, id: ObjectId) -> Vec<egui::Pos2> {
    let one = connector(state, id);
    let [from, to] = [one.from, one.to].map(|id| state.diagram().shape(id).unwrap());
    let lanes = Lanes::of(state.diagram(), |shape| shape.frame);
    lanes.route(one, (from, from.frame), (to, to.frame))
}

#[test]
fn the_words_of_a_class_are_in_parts() {
    let words = "Dog\n--\n+ name\n- age\n====\n+ bark()";
    assert_eq!(Sections::of(words), [vec!["Dog"], vec!["+ name", "- age"], vec!["+ bark()"]]);
    // A minus with something after it is a member, and not a line.
    assert_eq!(Sections::of("- a\n-").len(), 1);
    let mut state = EditorState::default();
    let id = state.add_filled(ShapeKind::Class, words.repeat(3), pos2(0.0, 0.0));
    let frame = state.diagram().shape(id).unwrap().frame;
    assert!(frame.height() >= Sections::height(&words.repeat(3)));
    state.undo();
    assert!(state.diagram().shapes().is_empty(), "in one step");
}

#[test]
fn every_figure_goes_in_the_file_with_its_connectors() {
    let mut state = EditorState::default();
    draw_uml(&mut state);
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let read = serde_json::from_str::<DiagramFile>(&text).unwrap().into_draft().unwrap();
    assert_eq!(&read.diagram, state.diagram());
    // A usual connector says nothing of its look.
    let (mut state, [a, b]) = two();
    joined(&mut state, a, b, ConnectorLook::default());
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    assert!(!text.contains("look"));
}

#[test]
fn a_connector_turns_around_with_what_it_has() {
    let (mut state, [a, b]) = two();
    let look = ConnectorLook {
        start: Tip::FilledDiamond,
        start_words: "1".into(),
        end_words: "many".into(),
        line: LineStyle::Dashed,
        ..Default::default()
    };
    let id = joined(&mut state, a, b, look.clone());
    state.turn_connector(id);
    let one = connector(&state, id);
    assert_eq!((one.from, one.to), (b, a));
    assert_eq!(one.tips(), [Tip::Arrow, Tip::FilledDiamond]);
    assert_eq!((one.look.start_words.as_str(), one.look.end_words.as_str()), ("many", "1"));
    assert_eq!(one.look.line, LineStyle::Dashed);
    state.turn_connector(id);
    assert_eq!(connector(&state, id).tips(), [Tip::FilledDiamond, Tip::Arrow]);
    // The usual one only changes its direction.
    let id = joined(&mut state, a, b, ConnectorLook::default());
    state.turn_connector(id);
    assert!(connector(&state, id).look.is_usual());
}

#[test]
fn two_between_the_same_shapes_go_apart() {
    let (mut state, [a, b]) = two();
    let first = joined(&mut state, a, b, ConnectorLook::default());
    let alone = route(&state, first);
    for way in LineWay::ALL {
        let look = ConnectorLook { way, ..Default::default() };
        let (mut state, [a, b]) = two();
        let ids = [(a, b), (b, a), (a, b)].map(|(a, b)| joined(&mut state, a, b, look.clone()));
        let middles = ids.map(|id| ConnectorRoute::middle(&route(&state, id)).unwrap());
        for (index, one) in middles.iter().enumerate() {
            for other in &middles[index + 1..] {
                assert!(one.distance(*other) > 15.0, "{way:?} {middles:?}");
            }
        }
    }
    assert!((alone[0].y - 0.0).abs() < 1.0, "alone it goes in the middle");
}

#[test]
fn a_connector_goes_back_to_its_own_shape() {
    let (mut state, [a, _]) = two();
    let id = joined(&mut state, a, a, ConnectorLook::default());
    let frame = state.diagram().shape(a).unwrap().frame;
    let route = route(&state, id);
    assert!(route[1..route.len() - 1].iter().skip(1).all(|point| !frame.contains(*point)));
    assert!((route[0].x - frame.right()).abs() < 1.0);
    assert!((route.last().unwrap().y - frame.top()).abs() < 1.0);
}

#[test]
fn a_straight_line_stops_at_the_edge() {
    let frame = Rect::from_center_size(pos2(0.0, 0.0), vec2(200.0, 100.0));
    for kind in [ShapeKind::Ellipse, ShapeKind::Diamond, ShapeKind::Rectangle, ShapeKind::Hexagon] {
        let shape = Shape::sample(kind, frame, Default::default());
        let place = Outline::toward_point(&shape, frame, pos2(900.0, 0.0));
        assert!((place - pos2(100.0, 0.0)).length() < 0.5, "{kind:?} {place:?}");
        let corner = Outline::toward_point(&shape, frame, pos2(200.0, 100.0));
        assert!(frame.expand(0.1).contains(corner));
        let is_square = kind == ShapeKind::Rectangle;
        assert_eq!((corner - frame.right_bottom()).length() < 1.0, is_square, "{kind:?}");
    }
}

#[test]
fn a_path_is_cut_and_its_corners_are_round() {
    let route = [pos2(0.0, 0.0), pos2(100.0, 0.0), pos2(100.0, 100.0)];
    let path = LinePath::rounded(&route, 10.0);
    assert!(path.iter().all(|point| point.distance(pos2(100.0, 0.0)) > 3.0));
    assert_eq!((path[0], *path.last().unwrap()), (route[0], route[2]));
    let cut = LinePath::cut(&route, 130.0);
    assert!((cut[0] - pos2(100.0, 30.0)).length() < 0.01);
    assert_eq!(LinePath::cut(&route, 900.0), [route[2]; 2], "nothing is left");
}

#[test]
fn every_figure_has_a_name_in_every_language() {
    for language in AppLanguage::ALL {
        let texts = language.texts();
        for words in [texts.uml_class_words, texts.uml_interface_words, texts.uml_table_words] {
            assert!(Sections::of(words).len() >= 2, "{words}");
        }
    }
}
