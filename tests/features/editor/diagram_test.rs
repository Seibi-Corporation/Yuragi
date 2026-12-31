use egui::{Rect, pos2, vec2};
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{Diagram, ObjectId, ShapeKind};

fn three() -> (Diagram, [ObjectId; 3]) {
    let mut diagram = Diagram::default();
    let ids = [0.0, 200.0, 400.0].map(|x| {
        let frame = Rect::from_min_size(pos2(x, 0.0), vec2(100.0, 50.0));
        diagram.add(ShapeKind::Rectangle, frame, YuragiSwatch::Paper)
    });
    (diagram, ids)
}

fn order(diagram: &Diagram) -> Vec<ObjectId> {
    diagram.shapes().iter().map(|shape| shape.id).collect()
}

#[test]
fn a_connector_needs_two_shapes_and_does_not_repeat() {
    let (mut diagram, [a, b, _]) = three();
    assert!(diagram.connect(a, b).is_some());
    assert_eq!(diagram.connect(a, b), None, "repeated");
    assert_eq!(diagram.connect(a, a), None, "with itself");
    assert_eq!(diagram.connect(a, ObjectId(99)), None, "with nothing");
    assert!(diagram.connect(b, a).is_some(), "the way back is another one");
}

#[test]
fn removing_a_shape_takes_its_connectors() {
    let (mut diagram, [a, b, c]) = three();
    diagram.connect(a, b);
    let kept = diagram.connect(b, c).unwrap();
    diagram.remove(&[a]);
    assert_eq!(order(&diagram), [b, c]);
    assert_eq!(diagram.connectors().iter().map(|one| one.id).collect::<Vec<_>>(), [kept]);
}

#[test]
fn a_number_is_never_used_again() {
    let (mut diagram, [_, _, c]) = three();
    diagram.remove(&[c]);
    let frame = Rect::from_min_size(pos2(0.0, 0.0), vec2(10.0, 10.0));
    assert_ne!(diagram.add(ShapeKind::Text, frame, YuragiSwatch::Paper), c);
}

#[test]
fn front_and_back_keep_the_order_of_the_rest() {
    let (mut diagram, [a, b, c]) = three();
    diagram.bring_to_front(&[a]);
    assert_eq!(order(&diagram), [b, c, a]);
    diagram.send_to_back(&[c, a]);
    assert_eq!(order(&diagram), [c, a, b]);
}

#[test]
fn bounds_cover_every_shape() {
    assert_eq!(Diagram::default().bounds(), None);
    let bounds = Rect::from_min_max(pos2(0.0, 0.0), pos2(500.0, 50.0));
    assert_eq!(three().0.bounds(), Some(bounds));
}
