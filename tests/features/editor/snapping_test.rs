use egui::{Rect, pos2, vec2};
use yuragi::features::editor::Snapping;

const REACH: f32 = 6.0;

fn at(x: f32, y: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(100.0, 50.0))
}

#[test]
fn an_edge_that_is_near_pulls_and_shows_a_guide() {
    let found = Snapping::of(at(203.0, 300.0), &[at(200.0, 0.0)], REACH);
    assert_eq!(found.offset.x, -3.0);
    let guide = found.guides[0];
    assert_eq!((guide.from, guide.to), (pos2(200.0, 0.0), pos2(200.0, 354.0)));
}

#[test]
fn centers_pull_too() {
    let small = Rect::from_center_size(pos2(252.0, 300.0), vec2(20.0, 20.0));
    assert_eq!(Snapping::of(small, &[at(200.0, 0.0)], REACH).offset.x, -2.0);
}

#[test]
fn with_nothing_near_it_goes_to_the_grid() {
    let found = Snapping::of(at(203.0, 301.0), &[at(900.0, 900.0)], REACH);
    assert_eq!(found.offset, vec2(-3.0, 3.0));
    assert!(found.guides.is_empty());
}
