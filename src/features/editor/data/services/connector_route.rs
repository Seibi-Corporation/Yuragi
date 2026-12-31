use egui::{Pos2, Rect, pos2};

use super::super::models::Side;
use crate::core::theme::YuragiCanvas;

/// Finds the way of a connector: straight lines with square turns.
pub struct ConnectorRoute;

impl ConnectorRoute {
    /// The points from the edge of one shape to the edge of the other.
    #[must_use]
    pub fn between(from: Rect, to: Rect) -> Vec<Pos2> {
        let (start_side, end_side) = Self::sides(from, to);
        let (start, end) = (start_side.middle(from), end_side.middle(to));
        if start_side == end_side {
            // One shape is over the other: go around on the right.
            let x = start.x.max(end.x) + YuragiCanvas::STUB;
            return vec![start, pos2(x, start.y), pos2(x, end.y), end];
        }
        let middle = start + (end - start) / 2.0;
        let (is_aligned, turns) = if start_side.is_horizontal() {
            (is_near(start.y, end.y), [pos2(middle.x, start.y), pos2(middle.x, end.y)])
        } else {
            (is_near(start.x, end.x), [pos2(start.x, middle.y), pos2(end.x, middle.y)])
        };
        if is_aligned { vec![start, end] } else { vec![start, turns[0], turns[1], end] }
    }

    /// The sides that face each other across the widest gap.
    fn sides(from: Rect, to: Rect) -> (Side, Side) {
        [
            (to.left() - from.right(), Side::Right, Side::Left),
            (from.left() - to.right(), Side::Left, Side::Right),
            (to.top() - from.bottom(), Side::Bottom, Side::Top),
            (from.top() - to.bottom(), Side::Top, Side::Bottom),
        ]
        .into_iter()
        .filter(|(gap, ..)| *gap > 0.0)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or((Side::Right, Side::Right), |(_, start, end)| (start, end))
    }

    /// The point halfway along the way.
    #[must_use]
    pub fn middle(points: &[Pos2]) -> Option<Pos2> {
        let length: f32 = points.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        let mut left = length / 2.0;
        for pair in points.windows(2) {
            let step = pair[0].distance(pair[1]);
            if step >= left && step > 0.0 {
                return Some(pair[0].lerp(pair[1], left / step));
            }
            left -= step;
        }
        points.first().copied()
    }

    /// How far a point is from the way.
    #[must_use]
    pub fn distance(points: &[Pos2], point: Pos2) -> f32 {
        points
            .windows(2)
            .map(|pair| {
                let line = pair[1] - pair[0];
                let along = (point - pair[0]).dot(line) / line.length_sq().max(f32::EPSILON);
                point.distance(pair[0] + line * along.clamp(0.0, 1.0))
            })
            .fold(f32::INFINITY, f32::min)
    }
}

fn is_near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1.0
}
