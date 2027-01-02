use egui::{Pos2, Rect, Vec2, pos2, vec2};

use super::super::models::{Shape, ShapeKind};
use super::DrawingMesh;
use crate::core::theme::{YuragiCanvas, YuragiRadius};

/// How many points make an outline. A multiple of 4 has the middle of every
/// side, and of 8 also the corners of a square.
const POINTS: u16 = 96;
const FINE: u16 = 768;

/// The edge of a figure as points that go around it, always from the right and
/// always the same number, so one can turn into another.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline(Vec<Pos2>);

impl Outline {
    #[must_use]
    pub fn of(kind: ShapeKind, frame: Rect, zoom: f32) -> Self {
        Self::with_points(kind, frame, zoom, POINTS)
    }

    /// With round corners also from very near, for what rests.
    #[must_use]
    pub fn fine(kind: ShapeKind, frame: Rect, zoom: f32) -> Self {
        Self::with_points(kind, frame, zoom, FINE)
    }

    fn with_points(kind: ShapeKind, frame: Rect, zoom: f32, count: u16) -> Self {
        let half = frame.size() / 2.0;
        let points = (0..count).map(|index| {
            let along = f32::from(index) / f32::from(count);
            // Around the corners of the frame, so long sides get their points.
            let way = around_square(along);
            let place = reach(kind, way) * half;
            let radius = match kind {
                ShapeKind::Rounded
                | ShapeKind::Button
                | ShapeKind::Story
                | ShapeKind::Tech
                | ShapeKind::Plan => YuragiRadius::PANEL * zoom,
                ShapeKind::Picture => YuragiCanvas::PICTURE_ROUND * zoom,
                _ => 0.0,
            };
            frame.center() + round_corner(place, half, radius)
        });
        Self(points.collect())
    }

    /// With corners as round as they are asked.
    #[must_use]
    pub fn round(frame: Rect, radius: f32) -> Self {
        Self::of(ShapeKind::Rounded, frame, radius / YuragiRadius::PANEL)
    }

    /// The one of any shape. A drawing gives its longest line.
    #[must_use]
    pub fn of_shape(shape: &Shape, frame: Rect, zoom: f32) -> Self {
        let Some(drawing) = &shape.drawing else { return Self::of(shape.kind, frame, zoom) };
        let long =
            |line: &[Pos2]| -> f32 { line.windows(2).map(|pair| pair[0].distance(pair[1])).sum() };
        let lines = DrawingMesh::of(drawing).lines.iter().map(|(line, _)| line.as_slice());
        let longest = lines.max_by(|one, two| long(one).total_cmp(&long(two))).unwrap_or_default();
        let place = |at: Pos2| frame.min + at.to_vec2() * frame.size();
        Self(around(longest).into_iter().map(place).collect())
    }

    /// Where the edge of a shape is, going from its middle to a point.
    #[must_use]
    pub fn toward_point(shape: &Shape, frame: Rect, point: Pos2) -> Pos2 {
        let half = (frame.size() / 2.0).max(Vec2::splat(1.0));
        let way = (point - frame.center()) / half;
        let most = way.abs().max_elem();
        if most < f32::EPSILON {
            return frame.center();
        }
        frame.center() + reach(shape.kind, way / most) * half
    }

    #[must_use]
    pub fn points(&self) -> &[Pos2] {
        &self.0
    }

    /// It is all there is of the figure, with nothing drawn inside.
    #[must_use]
    pub const fn is_whole(kind: ShapeKind) -> bool {
        matches!(
            kind,
            ShapeKind::Rectangle
                | ShapeKind::Rounded
                | ShapeKind::Ellipse
                | ShapeKind::Diamond
                | ShapeKind::Parallelogram
                | ShapeKind::Triangle
                | ShapeKind::Hexagon
                | ShapeKind::Picture
                | ShapeKind::Cube
        )
    }

    /// Between this one and another: 0 is this, and 1 the other.
    #[must_use]
    pub fn toward(&self, other: &Self, done: f32) -> Self {
        Self(self.0.iter().zip(&other.0).map(|(from, to)| from.lerp(*to, done)).collect())
    }

    #[must_use]
    pub fn turned(&self, center: Pos2, angle: f32) -> Self {
        let turn = egui::emath::Rot2::from_angle(angle);
        self.each(|point| center + turn * (point - center))
    }

    #[must_use]
    pub fn each(&self, change: impl Fn(Pos2) -> Pos2) -> Self {
        Self(self.0.iter().map(|point| change(*point)).collect())
    }
}

/// The same number of points along a closed line, from the one that is most to
/// the right and as the clock goes, like every other figure.
fn around(line: &[Pos2]) -> Vec<Pos2> {
    let pairs = || line.iter().zip(line.iter().cycle().skip(1));
    let area: f32 = pairs().map(|(a, b)| a.x * b.y - b.x * a.y).sum();
    let first = line.iter().enumerate().max_by(|one, two| one.1.x.total_cmp(&two.1.x));
    let first = first.map_or(0, |(index, _)| index);
    let count = line.len();
    let turn = |step: usize| {
        let step = if area < 0.0 { count - step % count } else { step };
        line[(first + step) % count]
    };
    if count == 0 {
        return vec![Pos2::ZERO; usize::from(POINTS)];
    }
    let length: f32 = pairs().map(|(a, b)| a.distance(*b)).sum();
    let mut points = Vec::with_capacity(usize::from(POINTS));
    let (mut step, mut walked) = (0, 0.0);
    for index in 0..POINTS {
        let goal = length * f32::from(index) / f32::from(POINTS);
        while walked + turn(step).distance(turn(step + 1)) < goal && step < count {
            walked += turn(step).distance(turn(step + 1));
            step += 1;
        }
        let stretch = turn(step).distance(turn(step + 1)).max(f32::EPSILON);
        points.push(turn(step).lerp(turn(step + 1), ((goal - walked) / stretch).clamp(0.0, 1.0)));
    }
    points
}

/// A point of the square from -1 to 1: 0 is the middle of its right side.
fn around_square(along: f32) -> Vec2 {
    let side = (along * 8.0 + 1.0).rem_euclid(8.0);
    match side {
        side if side < 2.0 => vec2(1.0, side - 1.0),
        side if side < 4.0 => vec2(3.0 - side, 1.0),
        side if side < 6.0 => vec2(-1.0, 5.0 - side),
        side => vec2(side - 7.0, -1.0),
    }
}

/// Where the edge of a figure is in that direction, in halves of its frame.
fn reach(kind: ShapeKind, way: Vec2) -> Vec2 {
    let corners: &[(f32, f32)] = match kind {
        ShapeKind::Ellipse | ShapeKind::Lamp | ShapeKind::Start | ShapeKind::Finish => {
            return way.normalized();
        }
        ShapeKind::Switch => return rounded(way),
        ShapeKind::Diamond => &[(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)],
        ShapeKind::Triangle => &[(0.0, -1.0), (1.0, 1.0), (-1.0, 1.0)],
        ShapeKind::Hexagon => {
            &[(-0.75, -1.0), (0.75, -1.0), (1.0, 0.0), (0.75, 1.0), (-0.75, 1.0), (-1.0, 0.0)]
        }
        ShapeKind::Parallelogram => &[(-0.75, -1.0), (1.0, -1.0), (0.75, 1.0), (-1.0, 1.0)],
        _ => return way,
    };
    let sides = corners.iter().zip(corners.iter().cycle().skip(1));
    let nearest = sides.filter_map(|(a, b)| crossing(way, pos2(a.0, a.1), pos2(b.0, b.1)));
    way * nearest.fold(1.0, f32::min)
}

/// Takes in what is outside of a round corner. `half` is from the center to
/// the corner.
fn round_corner(place: Vec2, half: Vec2, radius: f32) -> Vec2 {
    let radius = radius.min(half.min_elem());
    let middle = half - Vec2::splat(radius);
    let out = place.abs() - middle;
    if radius <= 0.0 || out.x <= 0.0 || out.y <= 0.0 {
        return place;
    }
    let corner = middle + out.normalized() * radius;
    corner * vec2(place.x.signum(), place.y.signum())
}

/// The square with its corners taken in a little.
fn rounded(way: Vec2) -> Vec2 {
    let round = way.normalized() * 1.25;
    if round.length() < way.length() { round } else { way }
}

/// How far along `way`, from the center, it meets the side from `a` to `b`.
fn crossing(way: Vec2, a: Pos2, b: Pos2) -> Option<f32> {
    let side = b - a;
    let cross = |u: Vec2, v: Vec2| u.x * v.y - u.y * v.x;
    let across = cross(way, side);
    if across.abs() < f32::EPSILON {
        return None;
    }
    let far = cross(a.to_vec2(), side) / across;
    let along = cross(a.to_vec2(), way) / across;
    // A hair more at both ends, for the ones that go through a corner.
    ((-0.001..=1.001).contains(&along) && far > 0.0).then_some(far)
}
