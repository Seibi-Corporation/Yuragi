use egui::{Pos2, Rect, pos2, vec2};
use yuragi::features::editor::ConnectorRoute;

fn at(x: f32, y: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(100.0, 50.0))
}

fn turns_are_square(route: &[Pos2]) -> bool {
    route.windows(2).all(|pair| pair[0].x == pair[1].x || pair[0].y == pair[1].y)
}

#[test]
fn shapes_in_line_get_a_straight_connector() {
    let route = ConnectorRoute::between(at(0.0, 0.0), at(200.0, 0.0));
    assert_eq!(route, [pos2(100.0, 25.0), pos2(200.0, 25.0)]);
    let route = ConnectorRoute::between(at(0.0, 200.0), at(0.0, 0.0));
    assert_eq!(route, [pos2(50.0, 200.0), pos2(50.0, 50.0)]);
}

#[test]
fn it_starts_and_ends_on_the_edges_from_anywhere() {
    let from = at(0.0, 0.0);
    for x in [-400.0, -120.0, -30.0, 0.0, 30.0, 120.0, 400.0] {
        for y in [-400.0, -70.0, -20.0, 0.0, 20.0, 70.0, 400.0] {
            let to = at(x, y);
            let route = ConnectorRoute::between(from, to);
            assert!(turns_are_square(&route), "{x}, {y}: {route:?}");
            for (end, frame) in [(route[0], from), (route[route.len() - 1], to)] {
                assert!(frame.signed_distance_to_pos(end).abs() < 0.01, "{x}, {y}: {end:?}");
            }
        }
    }
}

#[test]
fn it_never_crosses_the_shapes_it_joins_when_there_is_room() {
    let from = at(0.0, 0.0);
    for (x, y) in [(300.0, 200.0), (-300.0, 90.0), (20.0, 300.0), (150.0, -200.0)] {
        let to = at(x, y);
        for pair in ConnectorRoute::between(from, to).windows(2) {
            let middle = pair[0].lerp(pair[1], 0.5);
            let inside = |frame: Rect| frame.shrink(1.0).contains(middle);
            assert!(!inside(from) && !inside(to), "{x}, {y}");
        }
    }
}

#[test]
fn finds_its_middle_and_how_far_a_point_is() {
    let route = [pos2(0.0, 0.0), pos2(100.0, 0.0), pos2(100.0, 20.0)];
    let middle = ConnectorRoute::middle(&route).unwrap();
    assert!(middle.distance(pos2(60.0, 0.0)) < 0.01, "{middle:?}");
    assert_eq!(ConnectorRoute::distance(&route, pos2(50.0, 7.0)), 7.0);
    assert_eq!(ConnectorRoute::distance(&route, pos2(103.0, 24.0)), 5.0);
    assert_eq!(ConnectorRoute::middle(&[]), None);
}
