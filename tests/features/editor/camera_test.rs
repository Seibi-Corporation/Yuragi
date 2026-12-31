use egui::{Rect, pos2, vec2};
use yuragi::core::theme::YuragiCanvas;
use yuragi::features::editor::Camera;

fn camera() -> Camera {
    let mut camera = Camera::default();
    camera.set_view(Rect::from_min_size(pos2(100.0, 50.0), vec2(800.0, 600.0)));
    camera
}

#[test]
fn a_point_goes_to_the_screen_and_back() {
    let mut camera = camera();
    camera.pan(vec2(37.0, -12.0));
    camera.zoom_by(1.7, pos2(300.0, 300.0));
    let point = pos2(123.0, 456.0);
    assert!(camera.to_diagram(camera.to_screen(point)).distance(point) < 0.01);
}

#[test]
fn zoom_keeps_what_is_under_the_pointer() {
    let mut camera = camera();
    let pointer = pos2(420.0, 333.0);
    let under = camera.to_diagram(pointer);
    camera.zoom_by(2.0, pointer);
    assert!(camera.to_diagram(pointer).distance(under) < 0.01);
}

#[test]
fn zoom_has_limits() {
    let mut camera = camera();
    camera.zoom_by(1000.0, pos2(0.0, 0.0));
    assert_eq!(camera.zoom(), YuragiCanvas::ZOOM_MAX);
    camera.zoom_by(0.000_01, pos2(0.0, 0.0));
    assert_eq!(camera.zoom(), YuragiCanvas::ZOOM_MIN);
}

#[test]
fn fit_shows_everything_and_never_enlarges() {
    let mut camera = camera();
    let large = Rect::from_min_size(pos2(-500.0, 200.0), vec2(4000.0, 900.0));
    camera.fit(large);
    assert!(camera.view().contains_rect(camera.rect_to_screen(large)));
    camera.fit(Rect::from_min_size(pos2(0.0, 0.0), vec2(10.0, 10.0)));
    assert_eq!(camera.zoom(), 1.0);
}

#[test]
fn reveal_moves_only_when_it_must() {
    let mut camera = camera();
    let before = camera;
    camera.reveal(Rect::from_min_size(pos2(200.0, 200.0), vec2(100.0, 50.0)));
    assert_eq!(camera, before);
    let far = Rect::from_min_size(pos2(3000.0, -900.0), vec2(100.0, 50.0));
    camera.reveal(far);
    assert!(camera.view().contains_rect(camera.rect_to_screen(far)));
}
