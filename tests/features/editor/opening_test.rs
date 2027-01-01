//! The things without a box, and their drawing opened in parts.

use egui::{Rect, Vec2, pos2};
use yuragi::core::theme::{YuragiSwatch, YuragiTheme};
use yuragi::features::editor::{
    Connector, ConnectorLook, ConnectorRoute, Diagram, EditorState, Event, Label, LineWay,
    ObjectId, ShapeKind, Tech, TechKind, TechPlaces, picture_of,
};

fn parts(label: Label) -> impl Fn(YuragiSwatch) -> Diagram {
    move |swatch| {
        let colors = swatch.colors(YuragiTheme::Light);
        picture_of(label).draw(colors.outline, colors, colors.fill)
    }
}

fn worker(state: &mut EditorState, x: f32) -> ObjectId {
    state.add_tech(Tech::thing("worker", Label::Worker), pos2(x, 200.0))
}

#[test]
fn a_thing_comes_without_a_box_and_the_lines_reach_its_drawing() {
    let mut state = EditorState::default();
    let [one, other] = [200.0, 600.0].map(|x| worker(&mut state, x));
    assert!(!state.diagram().shape(one).unwrap().tech.as_ref().unwrap().has_card);
    let route = |state: &EditorState, way| {
        let ends = [one, other].map(|id| state.diagram().shape(id).unwrap());
        let look = ConnectorLook { way, ..ConnectorLook::default() };
        let id = ObjectId::default();
        let line = Connector { id, from: one, to: other, from_pin: None, to_pin: None, look };
        ConnectorRoute::of(&line, (ends[0], ends[0].frame), (ends[1], ends[1].frame))
    };
    for way in LineWay::ALL {
        let shape = state.diagram().shape(one).unwrap();
        let drawing = TechPlaces::of(shape.tech.as_ref().unwrap(), shape.frame).drawing;
        let start = route(&state, way)[0];
        assert!((start.y - drawing.center().y).abs() < 1.0, "beside the drawing, not the name");
        assert!(start.x < shape.frame.right() && start.x > drawing.center().x);
    }
    let boxed = Tech { has_card: true, ..Tech::thing("worker", Label::Worker) };
    state.set_tech(one, boxed);
    let frame = state.diagram().shape(one).unwrap().frame;
    assert_eq!(route(&state, LineWay::Square)[0], frame.right_center());
}

#[test]
fn a_drawing_opens_in_its_parts() {
    for label in Label::THINGS {
        let mut state = EditorState::default();
        let id = state.add_tech(Tech::thing("one", label), pos2(200.0, 200.0));
        let frame = state.diagram().shape(id).unwrap().frame;
        let count = parts(label)(YuragiSwatch::Paper).shapes().len();
        state.open_drawing(id, parts(label));
        let shapes = state.diagram().shapes();
        assert_eq!(shapes.len(), count + 1, "{label:?}: its parts and its name");
        assert_eq!(state.selection().ids().len(), count + 1);
        assert_eq!(state.diagram().group_of(id).len(), count + 1);
        assert!(shapes.iter().all(|shape| shape.tech.is_none()));
        assert!(shapes.iter().all(|shape| frame.expand(1.0).contains_rect(shape.frame)));
        assert_eq!(shapes.last().unwrap().kind, ShapeKind::Text);
        let order = |diagram: &Diagram| {
            let drawn = diagram.shapes().iter().filter(|shape| shape.kind == ShapeKind::Drawing);
            drawn.map(|shape| shape.drawing.as_ref().unwrap().contours().len()).collect::<Vec<_>>()
        };
        assert_eq!(order(state.diagram()), order(&parts(label)(YuragiSwatch::Paper)));
        state.undo();
        assert!(state.diagram().shape(id).unwrap().tech.is_some());
    }
}

#[test]
fn an_open_drawing_keeps_its_lines_its_blocks_and_its_states() {
    let mut state = EditorState::default();
    let [one, other] = [200.0, 600.0].map(|x| worker(&mut state, x));
    state.select([one, other]);
    state.connect_selection();
    state.group_selection();
    state.add_script(other, Event::Pressed);
    state.add_state("busy");
    state.select([other]);
    state.nudge(Vec2::new(0.0, 160.0));
    state.set_swatch(YuragiSwatch::Green);
    state.select([one, other]);
    state.show_state(0);
    state.open_drawing(other, parts(Label::Worker));
    let parts = state.selection().ids().to_vec();
    assert_eq!(state.diagram().connectors().len(), 1);
    assert_eq!(state.diagram().scripts_of(other).count(), 1);
    assert_eq!(state.diagram().group_of(one).len(), parts.len() + 1);
    let bounds = |state: &EditorState| {
        let shapes = parts.iter().map(|id| state.diagram().shape(*id).unwrap());
        shapes.map(|shape| shape.frame).reduce(Rect::union).unwrap()
    };
    let was = bounds(&state);
    let paint = |state: &EditorState| state.diagram().shape(other).unwrap().drawing.clone();
    let before = paint(&state);
    state.show_state(1);
    let by = bounds(&state).min - was.min;
    assert!((by - Vec2::new(0.0, 160.0)).length() < 0.1, "{by:?}");
    assert_ne!(paint(&state), before, "green, as it was");
}

#[test]
fn a_logo_is_as_wide_as_it_is_tall() {
    let tech = Tech::new("Rust", TechKind::Language);
    let frame = Rect::from_min_size(pos2(0.0, 0.0), Vec2::splat(136.0));
    let body = TechPlaces::joined(&tech, frame);
    assert!((body.width() - body.height()).abs() < 0.1);
}

#[test]
fn a_painted_part_keeps_its_thick_line() {
    let mut state = EditorState::default();
    let id = worker(&mut state, 200.0);
    state.open_drawing(id, parts(Label::Worker));
    let paint = |state: &EditorState| {
        state.diagram().shape(id).unwrap().drawing.as_ref().unwrap().paint().unwrap()
    };
    let was = paint(&state);
    state.select([id]);
    state.set_swatch(YuragiSwatch::Crimson);
    let now = paint(&state);
    assert!(now.follows_palette && !was.follows_palette);
    assert_eq!(now.width, was.width);
}

#[test]
fn no_line_goes_over_a_name() {
    let mut state = EditorState::default();
    let [one, other] = [200.0, 600.0].map(|x| worker(&mut state, x));
    for by in [Vec2::new(0.0, 400.0), Vec2::new(-400.0, 400.0), Vec2::new(-200.0, 300.0)] {
        state.select([other]);
        state.nudge(by);
        let ends = [one, other].map(|id| state.diagram().shape(id).unwrap());
        for way in LineWay::ALL {
            let look = ConnectorLook { way, ..ConnectorLook::default() };
            let id = ObjectId::default();
            let line = Connector { id, from: one, to: other, from_pin: None, to_pin: None, look };
            let way = [(ends[0], ends[0].frame), (ends[1], ends[1].frame)];
            let route = ConnectorRoute::of(&line, way[0], way[1]);
            for shape in ends {
                let name = TechPlaces::of(shape.tech.as_ref().unwrap(), shape.frame).name;
                let name = name.shrink(name.height() / 4.0).shrink2(egui::vec2(20.0, 0.0));
                let points = route.windows(2).flat_map(|pair| {
                    (0..=100).map(|step| pair[0].lerp(pair[1], step as f32 / 100.0))
                });
                assert!(points.into_iter().all(|point| !name.contains(point)), "{by:?} {route:?}");
            }
        }
        state.select([other]);
        state.nudge(-by);
    }
}
