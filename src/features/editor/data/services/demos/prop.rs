use egui::{Pos2, Rect, Vec2, pos2, vec2};

use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiSwatch;

/// What a thing of a demo looks like.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PropKind {
    Rounded,
    Square,
    Circle,
    /// It is only its line.
    Frame,
    /// What is selected has it around.
    Chosen,
    /// From one corner to the other one, with its tip.
    Arrow,
    Line,
    Pointer,
    /// A word that nobody has to read.
    Word,
    /// To play a film.
    Triangle,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prop {
    pub kind: PropKind,
    pub from: Pos2,
    pub to: Pos2,
    pub swatch: YuragiSwatch,
    pub opacity: f32,
}

impl Prop {
    pub(super) const fn line(kind: PropKind, from: Pos2, to: Pos2) -> Self {
        Self { kind, from, to, swatch: YuragiSwatch::Ink, opacity: 1.0 }
    }

    /// By its middle and its size.
    pub(super) fn at(kind: PropKind, center: Pos2, size: Vec2, swatch: YuragiSwatch) -> Self {
        let half = size / 2.0;
        Self { kind, from: center - half, to: center + half, swatch, opacity: 1.0 }
    }

    /// The figure of almost every demo.
    pub(super) fn figure(center: Pos2, swatch: YuragiSwatch) -> Self {
        Self::at(PropKind::Rounded, center, vec2(48.0, 30.0), swatch)
    }

    pub(super) fn chosen(self) -> Self {
        let frame = self.rect().expand(4.0);
        Self { kind: PropKind::Chosen, from: frame.min, to: frame.max, ..self }
    }

    pub(super) const fn seen(self, opacity: f32) -> Self {
        Self { opacity, ..self }
    }

    pub(super) fn scaled(self, by: f32) -> Self {
        let rect = self.rect();
        Self::at(self.kind, rect.center(), rect.size() * by, self.swatch).seen(self.opacity)
    }

    #[must_use]
    pub fn rect(&self) -> Rect {
        Rect::from_two_pos(self.from, self.to)
    }
}

/// How much of a stretch of the demo has passed, softly.
pub(super) fn during(time: f32, from: f32, to: f32) -> f32 {
    let part = ((time - from) / (to - from)).clamp(0.0, 1.0);
    if part >= 1.0 { 1.0 } else { YuragiCurve::EASE_IN_OUT.at(part) }
}

/// The pointer, that goes by these places. Each one has its moment.
pub(super) fn pointer(time: f32, way: &[(f32, [f32; 2])]) -> Prop {
    let mut at = way.first().map_or(Pos2::ZERO, |(_, place)| pos2(place[0], place[1]));
    let mut before = 0.0;
    for (moment, place) in way {
        at = at.lerp(pos2(place[0], place[1]), during(time, before, *moment));
        before = *moment;
    }
    Prop::line(PropKind::Pointer, at, at + vec2(10.0, 14.0))
}
