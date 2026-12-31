//! The connectors that go around what is in their way.

use egui::{Pos2, Rect, pos2, vec2};
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{Connector, Diagram, Lanes, ObjectId, Shape, ShapeKind};

fn at(diagram: &mut Diagram, kind: ShapeKind, x: f32, y: f32, size: [f32; 2]) -> ObjectId {
    diagram.add(kind, Rect::from_min_size(pos2(x, y), size.into()), YuragiSwatch::default())
}

fn way(diagram: &Diagram, id: ObjectId) -> Vec<Pos2> {
    let one: &Connector = diagram.connector(id).unwrap();
    let [from, to]: [&Shape; 2] = [one.from, one.to].map(|id| diagram.shape(id).unwrap());
    let lanes = Lanes::of(diagram, |shape| shape.frame);
    lanes.route(one, (from, from.frame), (to, to.frame))
}

fn goes_over(way: &[Pos2], frame: Rect) -> bool {
    let frame = frame.shrink(1.0);
    way.windows(2).any(|pair| frame.intersects(Rect::from_two_pos(pair[0], pair[1])))
}

#[test]
fn a_connector_goes_around_a_shape() {
    let mut diagram = Diagram::default();
    let kind = ShapeKind::Rectangle;
    let size = [120.0, 60.0];
    let from = at(&mut diagram, kind, 0.0, 0.0, size);
    let to = at(&mut diagram, kind, 0.0, 400.0, size);
    let id = diagram.connect(from, to).unwrap();
    assert_eq!(way(&diagram, id).len(), 2, "straight while nothing is there");
    let wall = at(&mut diagram, kind, -200.0, 200.0, [520.0, 60.0]);
    let found = way(&diagram, id);
    assert!(!goes_over(&found, diagram.shape(wall).unwrap().frame), "{found:?}");
    let turns = found.windows(2).map(|pair| pair[1] - pair[0]);
    assert!(turns.into_iter().all(|line| line.x.abs() < 0.1 || line.y.abs() < 0.1));
}

#[test]
fn what_has_an_end_inside_is_not_in_the_way() {
    let mut diagram = Diagram::default();
    let house = at(&mut diagram, ShapeKind::Package, 0.0, 0.0, [300.0, 300.0]);
    let from = at(&mut diagram, ShapeKind::Rectangle, 90.0, 100.0, [120.0, 60.0]);
    let to = at(&mut diagram, ShapeKind::Rectangle, 90.0, 500.0, [120.0, 60.0]);
    let id = diagram.connect(from, to).unwrap();
    assert_eq!(way(&diagram, id).len(), 2);
    // To a package, it arrives at its box and not over its tab.
    let above = at(&mut diagram, ShapeKind::Rectangle, 90.0, -300.0, [120.0, 60.0]);
    let id = diagram.connect(above, house).unwrap();
    let end = way(&diagram, id).last().copied().unwrap();
    assert!(end.distance(pos2(150.0, 24.0)) < 0.1, "{end:?}");
}

#[test]
fn an_enormous_diagram_does_not_look_for_other_ways() {
    let mut diagram = Diagram::default();
    let place = |index: u16| vec2(f32::from(index % 40) * 200.0, f32::from(index / 40) * 200.0);
    let ids: Vec<_> = (0..400)
        .map(|index| {
            let place = place(index);
            at(&mut diagram, ShapeKind::Rectangle, place.x, place.y, [120.0, 60.0])
        })
        .collect();
    for pair in ids.windows(3) {
        diagram.connect(pair[0], pair[2]);
    }
    let started = std::time::Instant::now();
    let _ = Lanes::of(&diagram, |shape| shape.frame);
    assert!(started.elapsed().as_millis() < 200);
}
