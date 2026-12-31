use egui::{Rect, pos2, vec2};
use yuragi::features::editor::{Outline, ShapeKind};

fn frame() -> Rect {
    Rect::from_min_size(pos2(100.0, 50.0), vec2(160.0, 80.0))
}

fn has(outline: &Outline, x: f32, y: f32) -> bool {
    outline.points().iter().any(|point| point.distance(pos2(x, y)) < 0.5)
}

#[test]
fn it_goes_around_the_figure_by_its_corners() {
    let square = Outline::of(ShapeKind::Rectangle, frame(), 1.0);
    for (x, y) in [(100.0, 50.0), (260.0, 50.0), (260.0, 130.0), (100.0, 130.0)] {
        assert!(has(&square, x, y), "{x}, {y}");
    }
    let diamond = Outline::of(ShapeKind::Diamond, frame(), 1.0);
    assert!(has(&diamond, 180.0, 50.0) && has(&diamond, 260.0, 90.0));
    assert!(!has(&diamond, 100.0, 50.0));
    let triangle = Outline::of(ShapeKind::Triangle, frame(), 1.0);
    assert!(has(&triangle, 180.0, 50.0) && has(&triangle, 260.0, 130.0));
}

#[test]
fn every_figure_stays_in_its_frame_with_the_same_points() {
    let kinds = ShapeKind::FIGURES.into_iter().chain(ShapeKind::PARTS);
    for kind in kinds {
        let outline = Outline::of(kind, frame(), 1.0);
        assert_eq!(outline.points().len(), 96);
        let room = frame().expand(0.5);
        assert!(outline.points().iter().all(|point| room.contains(*point)), "{kind:?}");
    }
}

#[test]
fn half_way_is_between_both() {
    let square = Outline::of(ShapeKind::Rectangle, frame(), 1.0);
    let circle = Outline::of(ShapeKind::Ellipse, frame(), 1.0);
    assert_eq!(square.toward(&circle, 0.0), square);
    assert_eq!(square.toward(&circle, 1.0), circle);
    let half = square.toward(&circle, 0.5);
    let middle = square.points()[8].lerp(circle.points()[8], 0.5);
    assert!(half.points()[8].distance(middle) < 0.01);
}
