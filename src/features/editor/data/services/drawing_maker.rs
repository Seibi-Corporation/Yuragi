use egui::{Pos2, Rect, Vec2, vec2};
use kurbo::{BezPath, PathEl, Point, Shape as _};

use super::super::models::{Contour, Drawing, Knot, Paint, Shape, ShapeKind};
use super::drawing_mesh::{to_path, to_pos};
use crate::core::theme::{YuragiCanvas, YuragiRadius};

/// Makes drawings out of other things: figures, and the paths of a file.
pub struct DrawingMaker;

impl DrawingMaker {
    /// The contours of a shape in the diagram. `None` for the ones that are
    /// not a figure, as a text or a switch.
    #[must_use]
    pub fn contours(shape: &Shape) -> Option<Vec<Contour>> {
        if let Some(drawing) = &shape.drawing {
            return Some(drawing.placed(shape.frame));
        }
        let frame = shape.frame;
        let half = frame.size() / 2.0;
        let corners = |places: &[Vec2]| {
            let knots = places.iter().map(|way| Knot::corner(frame.center() + *way * half));
            Contour { knots: knots.collect(), is_closed: true }
        };
        let contour = match shape.kind {
            ShapeKind::Rectangle | ShapeKind::Picture => {
                corners(&[vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0)])
            }
            ShapeKind::Rounded => rounded(frame),
            ShapeKind::Ellipse => ellipse(frame),
            ShapeKind::Diamond => {
                corners(&[vec2(0.0, -1.0), vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-1.0, 0.0)])
            }
            ShapeKind::Parallelogram => {
                let lean = frame.height().min(frame.width()) / f32::from(2_u8) / frame.width();
                let lean = 1.0 - lean;
                corners(&[vec2(-lean, -1.0), vec2(1.0, -1.0), vec2(lean, 1.0), vec2(-1.0, 1.0)])
            }
            ShapeKind::Triangle => corners(&[vec2(0.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0)]),
            ShapeKind::Cylinder => return Some(cylinder(frame).into()),
            _ => return None,
        };
        Some(vec![contour])
    }

    /// The drawing of some contours of the diagram, and its frame.
    #[must_use]
    pub fn fit(contours: &[Contour], paint: Option<Paint>) -> Option<(Drawing, Rect)> {
        let bounds = contours.iter().filter(|contour| !contour.knots.is_empty()).map(|contour| {
            let bounds = to_path(contour).bounding_box();
            let min = to_pos(Point::new(bounds.x0, bounds.y0));
            Rect::from_min_max(min, to_pos(Point::new(bounds.x1, bounds.y1)))
        });
        let bounds = bounds.reduce(Rect::union)?;
        // A straight line has no height, and nothing can be a part of nothing.
        let size = bounds.size().max(Vec2::splat(YuragiCanvas::DRAWING_LEAST));
        let frame = Rect::from_center_size(bounds.center(), size);
        frame.is_finite().then(|| (Drawing::fitted(contours, frame, paint), frame))
    }

    /// The contours of a path of another library.
    #[must_use]
    pub fn from_path(path: &BezPath) -> Vec<Contour> {
        let mut contours: Vec<Contour> = Vec::new();
        let mut knots: Vec<Knot> = Vec::new();
        let mut finish = |knots: &mut Vec<Knot>, is_closed: bool| {
            let mut knots = std::mem::take(knots);
            if let ([first, .., last], true) = (knots.as_slice(), is_closed)
                && first.place().distance(last.place()) < YuragiCanvas::DRAWING_NEAR
            {
                // It came back to the start: they are the same point.
                let before = last.before;
                knots.pop();
                if let Some(first) = knots.first_mut() {
                    first.before = before;
                }
            }
            if knots.len() > 1 {
                contours.push(Contour { knots, is_closed });
            }
        };
        let curve = |knots: &mut Vec<Knot>, leave: Pos2, arrive: Pos2, end: Pos2| {
            if let Some(last) = knots.last_mut() {
                last.after = (leave - last.place()).into();
            }
            knots.push(Knot::new(end, arrive - end, Vec2::ZERO));
        };
        for element in path.elements() {
            match *element {
                PathEl::MoveTo(place) => {
                    finish(&mut knots, false);
                    knots.push(Knot::corner(to_pos(place)));
                }
                PathEl::LineTo(place) => knots.push(Knot::corner(to_pos(place))),
                PathEl::QuadTo(middle, end) => {
                    let (middle, end) = (to_pos(middle), to_pos(end));
                    let start = knots.last().map_or(end, Knot::place);
                    // The same curve with two handles.
                    let third = |from: Pos2| from + (middle - from) * 2.0 / f32::from(3_u8);
                    curve(&mut knots, third(start), third(end), end);
                }
                PathEl::CurveTo(leave, arrive, end) => {
                    curve(&mut knots, to_pos(leave), to_pos(arrive), to_pos(end));
                }
                PathEl::ClosePath => finish(&mut knots, true),
            }
        }
        finish(&mut knots, false);
        contours
    }
}

fn ellipse(frame: Rect) -> Contour {
    let half = frame.size() / 2.0;
    let knots = [Vec2::UP, Vec2::RIGHT, Vec2::DOWN, Vec2::LEFT].map(|way| {
        let handle = way.rot90() * half * YuragiCanvas::DRAWING_ROUND;
        // Around as the clock goes.
        Knot::new(frame.center() + way * half, handle, -handle)
    });
    Contour { knots: knots.to_vec(), is_closed: true }
}

fn rounded(frame: Rect) -> Contour {
    let radius = YuragiRadius::PANEL.min(frame.size().min_elem() / 2.0);
    let bend = radius * YuragiCanvas::DRAWING_ROUND;
    let sides = [
        (frame.left_top(), frame.right_top(), Vec2::RIGHT),
        (frame.right_top(), frame.right_bottom(), Vec2::DOWN),
        (frame.right_bottom(), frame.left_bottom(), Vec2::LEFT),
        (frame.left_bottom(), frame.left_top(), Vec2::UP),
    ];
    let knots = sides.into_iter().flat_map(|(from, to, way)| {
        [
            Knot::new(from + way * radius, way * -bend, Vec2::ZERO),
            Knot::new(to - way * radius, Vec2::ZERO, way * bend),
        ]
    });
    Contour { knots: knots.collect(), is_closed: true }
}

/// The outside of a cylinder: its lid is only a line inside.
/// Its edge, and the line of its lid.
fn cylinder(frame: Rect) -> [Contour; 2] {
    let deep = frame.height().min(frame.width()) / f32::from(8_u8);
    let (across, down) = (
        Vec2::RIGHT * frame.width() / 2.0 * YuragiCanvas::DRAWING_ROUND,
        Vec2::DOWN * deep * YuragiCanvas::DRAWING_ROUND,
    );
    let lid = Vec2::DOWN * deep;
    let knots = vec![
        Knot::new(frame.left_top() + lid, Vec2::ZERO, -down),
        Knot::new(frame.center_top(), -across, across),
        Knot::new(frame.right_top() + lid, -down, Vec2::ZERO),
        Knot::new(frame.right_bottom() - lid, Vec2::ZERO, down),
        Knot::new(frame.center_bottom(), across, -across),
        Knot::new(frame.left_bottom() - lid, down, Vec2::ZERO),
    ];
    let front = vec![
        Knot::new(frame.left_top() + lid, Vec2::ZERO, down),
        Knot::new(frame.center_top() + lid * 2.0, -across, across),
        Knot::new(frame.right_top() + lid, down, Vec2::ZERO),
    ];
    [Contour { knots, is_closed: true }, Contour { knots: front, is_closed: false }]
}
