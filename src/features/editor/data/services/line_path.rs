use egui::{Pos2, Rect, Vec2, pos2};

use super::super::models::{Shape, Side};
use super::Outline;
use crate::core::theme::YuragiCanvas;

/// The ways of a connector that have no square turns, and the points of any.
pub struct LinePath;

/// How many points make a curve, and a round corner.
const CURVE: u8 = 24;
const CORNER: u8 = 6;

impl LinePath {
    /// From the edge of one shape to the edge of the other, looking to their
    /// middles. `shift` puts it beside another one.
    #[must_use]
    pub fn straight(from: (&Shape, Rect), to: (&Shape, Rect), shift: f32) -> Vec<Pos2> {
        let (start, end) = (from.1.center(), to.1.center());
        let aside = (end - start).normalized().rot90() * shift;
        let leave = Outline::toward_point(from.0, from.1, end) + aside;
        vec![leave, Outline::toward_point(to.0, to.1, start) + aside]
    }

    /// Leaves and arrives straight, and bends between.
    #[must_use]
    pub fn curve(start: (Pos2, Side), end: (Pos2, Side)) -> Vec<Pos2> {
        let away = ((end.0 - start.0).length() / 2.0).max(YuragiCanvas::STUB);
        let first = start.0 + start.1.direction() * away;
        let second = end.0 + end.1.direction() * away;
        let points = (0..=CURVE).map(|step| {
            let along = f32::from(step) / f32::from(CURVE);
            let [a, b, c] =
                [start.0.lerp(first, along), first.lerp(second, along), second.lerp(end.0, along)];
            a.lerp(b, along).lerp(b.lerp(c, along), along)
        });
        points.collect()
    }

    /// From a shape to itself, around its corner. `shift` puts it further.
    #[must_use]
    pub fn around(frame: Rect, shift: f32) -> Vec<Pos2> {
        let away = YuragiCanvas::STUB + shift.abs();
        let part = frame.size() / f32::from(4_u8);
        let (right, top) = (frame.right() + away, frame.top() - away);
        vec![
            pos2(frame.right(), frame.top() + part.y),
            pos2(right, frame.top() + part.y),
            pos2(right, top),
            pos2(frame.right() - part.x, top),
            pos2(frame.right() - part.x, frame.top()),
        ]
    }

    /// The same way with its corners round, as points of the screen.
    #[must_use]
    pub fn rounded(route: &[Pos2], corner: f32) -> Vec<Pos2> {
        let (Some(first), Some(last)) = (route.first(), route.last()) else { return Vec::new() };
        let mut points = vec![*first];
        for turn in route.windows(3) {
            let [before, middle, after] = [turn[0], turn[1], turn[2]];
            let (into, out) = ((middle - before).normalized(), (after - middle).normalized());
            // Almost straight, as in a curve: there is no corner.
            if into.dot(out) > STRAIGHT {
                points.push(middle);
                continue;
            }
            let radius =
                corner.min(before.distance(middle) / 2.0).min(middle.distance(after) / 2.0);
            let (enter, leave) = (middle - into * radius, middle + out * radius);
            points.extend((0..=CORNER).map(|step| {
                let along = f32::from(step) / f32::from(CORNER);
                enter.lerp(middle, along).lerp(middle.lerp(leave, along), along)
            }));
        }
        points.push(*last);
        points
    }

    /// Takes a stretch out of the start, for what goes there.
    #[must_use]
    pub fn cut(points: &[Pos2], length: f32) -> Vec<Pos2> {
        let mut left = length;
        for (index, pair) in points.windows(2).enumerate() {
            let step = pair[0].distance(pair[1]);
            if step > left {
                let mut rest = vec![pair[0].lerp(pair[1], left / step)];
                rest.extend_from_slice(&points[index + 1..]);
                return rest;
            }
            left -= step;
        }
        points.last().map(|last| vec![*last, *last]).unwrap_or_default()
    }

    /// A little to the side of a point, along a way.
    #[must_use]
    pub fn beside(way: Vec2) -> Vec2 {
        let side = way.rot90();
        // Always above the line, or at its right.
        if side.y > 0.0 || (side.y.abs() < 0.5 && side.x < 0.0) { -side } else { side }
    }
}

/// The cosine of an angle that nobody sees as a corner.
const STRAIGHT: f32 = YuragiCanvas::NO_CORNER;
