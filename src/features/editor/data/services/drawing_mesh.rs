use egui::{Pos2, pos2};
use kurbo::{BezPath, PathEl, Point};
use lyon_tessellation::math::point;
use lyon_tessellation::path::Path;
use lyon_tessellation::{
    BuffersBuilder, FillOptions, FillRule, FillTessellator, FillVertex, VertexBuffers,
};

use super::super::models::{Contour, Drawing, FlatDrawing};
use crate::core::theme::YuragiCanvas;

/// Turns the curves of a drawing into lines and triangles.
pub struct DrawingMesh;

impl DrawingMesh {
    pub fn of(drawing: &Drawing) -> &FlatDrawing {
        drawing.flat(Self::flatten)
    }

    fn flatten(contours: &[Contour]) -> FlatDrawing {
        let lines: Vec<_> = contours
            .iter()
            .map(|contour| (flat_line(contour, YuragiCanvas::DRAWING_FLAT), contour.is_closed))
            .collect();
        let mut path = Path::builder();
        for (line, _) in lines.iter().filter(|(line, is_closed)| *is_closed && line.len() > 2) {
            let mut points = line.iter().map(|place| {
                point(place.x * YuragiCanvas::DRAWING_LARGE, place.y * YuragiCanvas::DRAWING_LARGE)
            });
            if let Some(first) = points.next() {
                path.begin(first);
                for next in points {
                    path.line_to(next);
                }
                path.end(true);
            }
        }
        let mut mesh: VertexBuffers<Pos2, u32> = VertexBuffers::new();
        let mut output = BuffersBuilder::new(&mut mesh, |vertex: FillVertex<'_>| {
            let place = vertex.position();
            pos2(place.x / YuragiCanvas::DRAWING_LARGE, place.y / YuragiCanvas::DRAWING_LARGE)
        });
        // An inner figure is a hole, in whatever way it was drawn.
        let options = FillOptions::default().with_fill_rule(FillRule::EvenOdd);
        let is_done = FillTessellator::new().tessellate_path(&path.build(), &options, &mut output);
        if is_done.is_err() {
            // Points on top of each other fill nothing: its line is still seen.
            mesh = VertexBuffers::new();
        }
        FlatDrawing { lines, corners: mesh.vertices, triangles: mesh.indices }
    }
}

/// The curves as another library wants them.
pub fn to_path(contour: &Contour) -> BezPath {
    let place = |at: Pos2| Point::new(at.x.into(), at.y.into());
    let mut path = BezPath::new();
    let Some(first) = contour.knots.first() else { return path };
    path.move_to(place(first.place()));
    for (from, to) in contour.stretches() {
        if from.after == [0.0, 0.0] && to.before == [0.0, 0.0] {
            path.line_to(place(to.place()));
        } else {
            let leave = from.place() + from.after.into();
            let arrive = to.place() + to.before.into();
            path.curve_to(place(leave), place(arrive), place(to.place()));
        }
    }
    if contour.is_closed {
        path.close_path();
    }
    path
}

/// The points along it, without the last one when it is the first again.
pub fn flat_line(contour: &Contour, tolerance: f64) -> Vec<Pos2> {
    let mut points: Vec<Pos2> = Vec::new();
    kurbo::flatten(to_path(contour), tolerance, |element| {
        if let PathEl::MoveTo(place) | PathEl::LineTo(place) = element {
            points.push(to_pos(place));
        }
    });
    if contour.is_closed && points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    points
}

#[expect(clippy::cast_possible_truncation, reason = "a screen needs no more")]
pub const fn to_pos(place: Point) -> Pos2 {
    pos2(place.x as f32, place.y as f32)
}
