use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;
use kurbo::simplify::{SimplifyOptLevel, SimplifyOptions, simplify_bezpath};
use kurbo::{BezPath, Point};

use super::super::models::{Contour, Knot};
use super::drawing_maker::DrawingMaker;
use super::drawing_mesh::flat_line;
use crate::core::theme::YuragiCanvas;

type Lines = Vec<Vec<[f64; 2]>>;

/// What to do with figures that touch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Combining {
    /// All of them become one.
    Join,
    /// The first one loses what the others cover.
    Cut,
    /// Only what they all share.
    Share,
    /// All except what they share.
    Except,
}

impl Combining {
    pub const ALL: [Self; 4] = [Self::Join, Self::Cut, Self::Share, Self::Except];

    /// The figures from the bottom to the top. Empty when nothing is left.
    #[must_use]
    pub fn of(self, figures: &[Vec<Contour>]) -> Vec<Contour> {
        let rule = match self {
            Self::Join => OverlayRule::Union,
            Self::Cut => OverlayRule::Difference,
            Self::Share => OverlayRule::Intersect,
            Self::Except => OverlayRule::Xor,
        };
        let mut figures = figures.iter().map(|figure| lines(figure));
        let Some(first) = figures.next() else { return Vec::new() };
        let result = figures.fold(first, |done, next| {
            let shapes = done.overlay(&next, rule, FillRule::EvenOdd);
            shapes.into_iter().flatten().collect()
        });
        result.iter().flat_map(|line| curves(line)).collect()
    }
}

/// Only what is closed has an inside.
fn lines(figure: &[Contour]) -> Lines {
    let closed = figure.iter().filter(|contour| contour.is_closed);
    let lines = closed.map(|contour| flat_line(contour, YuragiCanvas::COMBINE_FLAT));
    lines.map(|line| line.iter().map(|at| [at.x.into(), at.y.into()]).collect()).collect()
}

fn curves(line: &[[f64; 2]]) -> Vec<Contour> {
    // From a corner when it has one, or there would be a joint in a curve.
    let count = line.len();
    let place = |index: usize| Point::new(line[index % count][0], line[index % count][1]);
    let turns = |index: &usize| {
        let (one, two) =
            (place(*index) - place(index + count - 1), place(index + 1) - place(*index));
        one.cross(two).atan2(one.dot(two)).abs() > YuragiCanvas::COMBINE_TURN
    };
    if count < 3 {
        return Vec::new();
    }
    let first = (0..count).find(turns).unwrap_or_default();
    let mut path = BezPath::new();
    path.move_to(place(first));
    for index in 1..=count {
        path.line_to(place(first + index));
    }
    let options = SimplifyOptions::default()
        .angle_thresh(YuragiCanvas::COMBINE_TURN)
        .opt_level(SimplifyOptLevel::Optimize);
    let mut path = simplify_bezpath(path, YuragiCanvas::COMBINE_MISS, &options);
    path.close_path();
    let mut contours = DrawingMaker::from_path(&path);
    contours.iter_mut().for_each(merge_near);
    contours
}

/// Two points almost in the same place are one: nobody could pull them apart.
fn merge_near(contour: &mut Contour) {
    let mut knots: Vec<Knot> = Vec::with_capacity(contour.knots.len());
    let near = YuragiCanvas::COMBINE_NEAR;
    for knot in contour.knots.drain(..) {
        match knots.last_mut().filter(|last| last.place().distance(knot.place()) < near) {
            Some(last) => last.after = knot.after,
            None => knots.push(knot),
        }
    }
    if let [first, .., last] = knots.as_slice()
        && first.place().distance(last.place()) < near
    {
        let before = last.before;
        knots.pop();
        if let Some(first) = knots.first_mut() {
            first.before = before;
        }
    }
    contour.knots = knots;
}
