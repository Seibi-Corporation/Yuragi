use std::sync::{Arc, OnceLock};

use egui::{Pos2, Rect, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};

use crate::core::theme::YuragiCanvas;

/// A point of a line, and the two handles that bend it on each side. The
/// handles say how far they are from the point.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Knot {
    pub at: [f32; 2],
    #[serde(default, skip_serializing_if = "is_still")]
    pub before: [f32; 2],
    #[serde(default, skip_serializing_if = "is_still")]
    pub after: [f32; 2],
}

fn is_still(handle: &[f32; 2]) -> bool {
    *handle == [0.0, 0.0]
}

impl Knot {
    #[must_use]
    pub const fn corner(at: Pos2) -> Self {
        Self { at: [at.x, at.y], before: [0.0, 0.0], after: [0.0, 0.0] }
    }

    #[must_use]
    pub const fn new(at: Pos2, before: Vec2, after: Vec2) -> Self {
        Self { at: [at.x, at.y], before: [before.x, before.y], after: [after.x, after.y] }
    }

    #[must_use]
    pub const fn place(&self) -> Pos2 {
        pos2(self.at[0], self.at[1])
    }

    /// One of its handles is out.
    #[must_use]
    pub fn is_bent(&self) -> bool {
        !is_still(&self.before) || !is_still(&self.after)
    }

    /// The same one seen in another place: the point goes through `place`, and
    /// the handles only grow.
    fn mapped(&self, scale: Vec2, place: impl Fn(Pos2) -> Pos2) -> Self {
        let handle = |[x, y]: [f32; 2]| vec2(x, y) * scale;
        Self::new(place(self.place()), handle(self.before), handle(self.after))
    }
}

/// A line that goes from knot to knot, and perhaps back to the first.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Contour {
    pub knots: Vec<Knot>,
    #[serde(default)]
    pub is_closed: bool,
}

impl Contour {
    /// The knots at both ends of each stretch.
    pub fn stretches(&self) -> impl Iterator<Item = (Knot, Knot)> {
        let last = self.is_closed.then(|| self.knots.first()).flatten();
        self.knots.iter().zip(self.knots.iter().skip(1).chain(last)).map(|(a, b)| (*a, *b))
    }
}

/// The colors that a drawing brings, as the parts of an SVG. Without them it
/// has the ones of the palette.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Paint {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<[u8; 4]>,
    /// The fill goes little by little to another color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade: Option<Fade>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<[u8; 4]>,
    #[serde(default)]
    pub width: f32,
    /// The person painted it: what has a color takes the ones of the palette,
    /// and its line stays as thick as it was.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub follows_palette: bool,
}

/// The color at the other side, and the way to it: 0 is to the right, and 90
/// down. Both colors are at the corners of the frame. A round one goes from a
/// place of the frame to all the sides.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Fade {
    pub to: [u8; 4],
    pub degrees: f32,
    /// Where the middle of a round one is, from 0 to 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<[f32; 2]>,
}

impl Fade {
    /// Where the first color is and where the last one, in a frame that goes
    /// from 0 to 1.
    #[must_use]
    pub fn ends(&self) -> [Vec2; 2] {
        let way = Vec2::angled(self.degrees.to_radians());
        let reach = way * (way.x.abs() + way.y.abs()) / 2.0;
        [Vec2::splat(0.5) - reach, Vec2::splat(0.5) + reach]
    }

    /// The middle of a round one is inside of its frame.
    fn is_right(&self) -> bool {
        let is_inside = |at: &f32| (0.0..=1.0).contains(at);
        self.degrees.is_finite() && self.round.is_none_or(|middle| middle.iter().all(is_inside))
    }

    /// How far the last color of a round one is: at the corner that is farthest.
    #[must_use]
    pub fn reach(middle: [f32; 2]) -> f32 {
        let side = |at: f32| at.abs().max((1.0 - at).abs());
        Vec2::from(middle.map(side)).length()
    }

    /// How much of the last color a place of that frame has.
    #[must_use]
    pub fn part(&self, place: Vec2) -> f32 {
        if let Some(middle) = self.round {
            return ((place - Vec2::from(middle)).length() / Self::reach(middle)).min(1.0);
        }
        let [start, end] = self.ends();
        let way = end - start;
        ((place - start).dot(way) / way.length_sq()).clamp(0.0, 1.0)
    }

    /// The color of a place of that frame.
    #[must_use]
    pub fn at(&self, from: [u8; 4], place: Vec2) -> [u8; 4] {
        let done = self.part(place);
        let mix = |one: usize| egui::lerp(f32::from(from[one])..=f32::from(self.to[one]), done);
        [0, 1, 2, 3].map(|one| mix(one).round() as u8)
    }
}

/// A figure that a person made point by point. Its points go from 0 to 1 in
/// the frame of the shape, so it grows with it. Its copies share it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(from = "DrawingEntry", into = "DrawingEntry")]
pub struct Drawing(Arc<Content>);

#[derive(Debug)]
struct Content {
    contours: Vec<Contour>,
    paint: Option<Paint>,
    flat: OnceLock<FlatDrawing>,
}

/// How it goes in a file.
#[derive(Serialize, Deserialize)]
struct DrawingEntry {
    contours: Vec<Contour>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    paint: Option<Paint>,
}

/// The same drawing in short straight lines and triangles, ready to paint.
#[derive(Debug, Clone, Default)]
pub struct FlatDrawing {
    /// Each one, and if it closes.
    pub lines: Vec<(Vec<Pos2>, bool)>,
    pub corners: Vec<Pos2>,
    /// Three places of `corners` for each triangle.
    pub triangles: Vec<u32>,
}

impl From<DrawingEntry> for Drawing {
    fn from(entry: DrawingEntry) -> Self {
        Self::new(entry.contours, entry.paint)
    }
}

impl From<Drawing> for DrawingEntry {
    fn from(drawing: Drawing) -> Self {
        Self { contours: drawing.contours().to_vec(), paint: drawing.paint() }
    }
}

impl PartialEq for Drawing {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
            || (self.0.paint == other.0.paint && self.0.contours == other.0.contours)
    }
}

impl Drawing {
    /// More points than anybody draws: a file with more is a mistake.
    const MOST: usize = 20_000;
    /// Points can leave their frame a little, not this much.
    const FAR: f32 = YuragiCanvas::DRAWING_LARGE;

    #[must_use]
    pub fn new(contours: Vec<Contour>, paint: Option<Paint>) -> Self {
        Self(Arc::new(Content { contours, paint, flat: OnceLock::new() }))
    }

    #[must_use]
    pub fn contours(&self) -> &[Contour] {
        &self.0.contours
    }

    #[must_use]
    pub fn paint(&self) -> Option<Paint> {
        self.0.paint
    }

    #[must_use]
    pub fn painted(&self, paint: Option<Paint>) -> Self {
        Self::new(self.0.contours.clone(), paint)
    }

    /// Made once with `flatten`, and kept.
    pub fn flat(&self, flatten: impl FnOnce(&[Contour]) -> FlatDrawing) -> &FlatDrawing {
        self.0.flat.get_or_init(|| flatten(&self.0.contours))
    }

    /// Its contours in the diagram, for a shape with this frame.
    #[must_use]
    pub fn placed(&self, frame: Rect) -> Vec<Contour> {
        let size = frame.size();
        map(&self.0.contours, size, |at| frame.min + at.to_vec2() * size)
    }

    /// The other way: contours of the diagram, and the frame they fill.
    #[must_use]
    pub fn fitted(contours: &[Contour], frame: Rect, paint: Option<Paint>) -> Self {
        let scale = vec2(frame.width().recip(), frame.height().recip());
        Self::new(map(contours, scale, |at| ((at - frame.min) * scale).to_pos2()), paint)
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        let knots = || self.0.contours.iter().flat_map(|contour| &contour.knots);
        let is_near = |number: &f32| number.is_finite() && number.abs() <= Self::FAR;
        knots().count() <= Self::MOST
            && self.0.contours.iter().all(|contour| contour.knots.len() > 1)
            && !self.0.contours.is_empty()
            && knots()
                .all(|knot| knot.at.iter().chain(&knot.before).chain(&knot.after).all(is_near))
            && self.0.paint.is_none_or(|paint| {
                is_near(&paint.width)
                    && paint.width >= 0.0
                    && paint.fade.is_none_or(|fade| fade.is_right())
            })
    }

    /// Half way to another one with the same points: each goes to its own.
    #[must_use]
    pub fn toward(&self, other: &Self, done: f32) -> Option<Self> {
        let (ours, theirs) = (self.contours(), other.contours());
        let is_like = |(one, two): (&Contour, &Contour)| {
            one.knots.len() == two.knots.len() && one.is_closed == two.is_closed
        };
        if ours.len() != theirs.len() || !ours.iter().zip(theirs).all(is_like) {
            return None;
        }
        let mix = |a: [f32; 2], b: [f32; 2]| [0, 1].map(|one| egui::lerp(a[one]..=b[one], done));
        let contours = ours.iter().zip(theirs).map(|(one, two)| Contour {
            is_closed: one.is_closed,
            knots: one
                .knots
                .iter()
                .zip(&two.knots)
                .map(|(a, b)| Knot {
                    at: mix(a.at, b.at),
                    before: mix(a.before, b.before),
                    after: mix(a.after, b.after),
                })
                .collect(),
        });
        Some(Self::new(contours.collect(), other.paint()))
    }
}

fn map(contours: &[Contour], scale: Vec2, place: impl Fn(Pos2) -> Pos2) -> Vec<Contour> {
    let contours = contours.iter().map(|contour| Contour {
        is_closed: contour.is_closed,
        knots: contour.knots.iter().map(|knot| knot.mapped(scale, &place)).collect(),
    });
    contours.collect()
}
