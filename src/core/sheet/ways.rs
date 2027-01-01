use egui::epaint::{CircleShape, EllipseShape, PathShape, RectShape};
use egui::{Color32, Pos2, Stroke, StrokeKind};
use kurbo::{Affine, BezPath, Point, RoundedRect, RoundedRectRadii, Shape as _};

use super::mark::{Ink, Way};

/// How near to a real circle its curves are.
const ROUND: f64 = 1.0 / 128.0;

pub(super) fn point(at: Pos2) -> Point {
    Point::new(at.x.into(), at.y.into())
}

fn way(path: BezPath, fill: Color32, line: Stroke) -> Way {
    Way {
        path,
        fill: (fill != Color32::TRANSPARENT).then_some(Ink::Flat(fill)),
        line: has_line(line).then_some(line),
        is_round: false,
    }
}

fn has_line(line: Stroke) -> bool {
    line.width > 0.0 && line.color != Color32::TRANSPARENT
}

pub(super) fn circle(shape: &CircleShape) -> Way {
    let circle = kurbo::Circle::new(point(shape.center), shape.radius.into());
    way(circle.to_path(ROUND), shape.fill, shape.stroke)
}

pub(super) fn ellipse(shape: &EllipseShape) -> Way {
    let radii = (f64::from(shape.radius.x), f64::from(shape.radius.y));
    let ellipse = kurbo::Ellipse::new(point(shape.center), radii, shape.angle.into());
    way(ellipse.to_path(ROUND), shape.fill, shape.stroke)
}

/// A box. Its line can be inside or outside of its edge, and then it is another
/// figure.
pub(super) fn boxes(shape: &RectShape) -> Vec<Way> {
    let by = match shape.stroke_kind {
        StrokeKind::Inside => -shape.stroke.width / 2.0,
        StrokeKind::Middle => 0.0,
        StrokeKind::Outside => shape.stroke.width / 2.0,
    };
    let fill = way(frame(shape, 0.0), shape.fill, Stroke::NONE);
    if !has_line(shape.stroke) {
        return vec![fill];
    }
    if by == 0.0 {
        return vec![way(frame(shape, 0.0), shape.fill, shape.stroke)];
    }
    vec![fill, way(frame(shape, by), Color32::TRANSPARENT, shape.stroke)]
}

fn frame(shape: &RectShape, by: f32) -> BezPath {
    let rect = shape.rect.expand(by);
    let radius = |one: u8| {
        let one = f32::from(one);
        // A sharp corner stays sharp.
        f64::from(if one > 0.0 { (one + by).max(0.0) } else { 0.0 })
    };
    let corners = shape.corner_radius;
    let radii = RoundedRectRadii::new(
        radius(corners.nw),
        radius(corners.ne),
        radius(corners.se),
        radius(corners.sw),
    );
    let whole = kurbo::Rect::from_points(point(rect.min), point(rect.max));
    let mut path = if radii.as_single_radius() == Some(0.0) {
        whole.to_path(ROUND)
    } else {
        RoundedRect::from_rect(whole, radii).to_path(ROUND)
    };
    if shape.angle != 0.0 {
        path.apply_affine(Affine::rotate_about(shape.angle.into(), point(rect.center())));
    }
    path
}

pub(super) fn line(points: [Pos2; 2], stroke: Stroke) -> Way {
    way(through(&points, false), Color32::TRANSPARENT, stroke)
}

pub(super) fn path(shape: &PathShape, color: Color32) -> Way {
    let stroke = Stroke::new(shape.stroke.width, color);
    way(through(&shape.points, shape.closed), shape.fill, stroke)
}

fn through(points: &[Pos2], is_closed: bool) -> BezPath {
    let mut path = BezPath::new();
    let mut points = points.iter().map(|at| point(*at));
    if let Some(first) = points.next() {
        path.move_to(first);
        points.for_each(|next| path.line_to(next));
        if is_closed {
            path.close_path();
        }
    }
    path
}

/// A curve that leaves and arrives by its middle points.
pub(super) fn curve(points: &[Pos2], is_closed: bool, fill: Color32, stroke: Stroke) -> Way {
    let mut path = BezPath::new();
    match *points {
        [from, by, to] => {
            path.move_to(point(from));
            path.quad_to(point(by), point(to));
        }
        [from, leave, arrive, to] => {
            path.move_to(point(from));
            path.curve_to(point(leave), point(arrive), point(to));
        }
        _ => {}
    }
    if is_closed {
        path.close_path();
    }
    way(path, fill, stroke)
}
