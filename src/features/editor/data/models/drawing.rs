use std::sync::{Arc, OnceLock};

use egui::{Pos2, Rect, Vec2, pos2, vec2};
use serde::{Deserialize, Serialize};

use super::{Math, Paint};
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

/// A figure that a person made point by point. Its points go from 0 to 1 in
/// the frame of the shape, so it grows with it. Its copies share it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(from = "DrawingEntry", into = "DrawingEntry")]
pub struct Drawing(Arc<Content>);

#[derive(Debug)]
struct Content {
    contours: Vec<Contour>,
    paint: Option<Paint>,
    /// What is written, when it is a formula.
    math: Option<Math>,
    flat: OnceLock<FlatDrawing>,
}

/// How it goes in a file.
#[derive(Serialize, Deserialize)]
struct DrawingEntry {
    contours: Vec<Contour>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    paint: Option<Paint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    math: Option<Math>,
}

/// The same drawing in short straight lines and triangles, ready to paint.
#[derive(Debug, Clone, Default)]
pub struct FlatDrawing {
    /// Each one, and if it closes.
    pub lines: Vec<(Vec<Pos2>, bool)>,
    pub corners: Vec<Pos2>,
    /// Three places of `corners` for each triangle.
    pub triangles: Vec<u32>,
    /// Where each sign of a formula ends, in the three lists.
    pub signs: Vec<[usize; 3]>,
}

impl From<DrawingEntry> for Drawing {
    fn from(entry: DrawingEntry) -> Self {
        Self::made(entry.contours, entry.paint, entry.math)
    }
}

impl From<Drawing> for DrawingEntry {
    fn from(drawing: Drawing) -> Self {
        Self {
            contours: drawing.contours().to_vec(),
            paint: drawing.paint(),
            math: drawing.math().cloned(),
        }
    }
}

impl PartialEq for Drawing {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
            || (self.0.paint == other.0.paint
                && self.0.math == other.0.math
                && self.0.contours == other.0.contours)
    }
}

impl Drawing {
    /// More points than anybody draws: a file with more is a mistake.
    const MOST: usize = 20_000;
    /// Points can leave their frame a little, not this much.
    const FAR: f32 = YuragiCanvas::DRAWING_LARGE;

    #[must_use]
    pub fn new(contours: Vec<Contour>, paint: Option<Paint>) -> Self {
        Self::made(contours, paint, None)
    }

    fn made(contours: Vec<Contour>, paint: Option<Paint>, math: Option<Math>) -> Self {
        Self(Arc::new(Content { contours, paint, math, flat: OnceLock::new() }))
    }

    /// A formula: its contours are the signs of `math`, one after another.
    #[must_use]
    pub fn written(contours: Vec<Contour>, math: Math) -> Self {
        Self::made(contours, Some(Paint::INK), Some(math))
    }

    /// What is written, when it is a formula. Its points changed, it is not one.
    #[must_use]
    pub fn math(&self) -> Option<&Math> {
        self.0.math.as_ref()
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
        Self::made(self.0.contours.clone(), paint, self.0.math.clone())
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
            && self.math().is_none_or(|math| math.is_right(self.0.contours.len()))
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
