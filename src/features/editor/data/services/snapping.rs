use egui::{Pos2, Rect, Vec2, pos2};

use crate::core::theme::YuragiCanvas;

/// A line that shows what something is aligned with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guide {
    pub from: Pos2,
    pub to: Pos2,
}

/// Puts what a person moves in line with the rest.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapping {
    /// What to add to the position.
    pub offset: Vec2,
    pub guides: Vec<Guide>,
}

impl Snapping {
    /// Looks for an edge or a center closer than `reach`; with none, the grid.
    #[must_use]
    pub fn of(moving: Rect, others: &[Rect], reach: f32) -> Self {
        let mut found = Self::default();
        let across =
            nearest(moving, others, reach, |rect| [rect.left(), rect.center().x, rect.right()]);
        let down =
            nearest(moving, others, reach, |rect| [rect.top(), rect.center().y, rect.bottom()]);
        found.offset.x = across.map_or_else(|| to_grid(moving.left()), |line| line.offset);
        found.offset.y = down.map_or_else(|| to_grid(moving.top()), |line| line.offset);

        let placed = moving.translate(found.offset);
        if let Some(line) = across {
            let both = placed.union(line.other);
            let (top, bottom) = (pos2(line.at, both.top()), pos2(line.at, both.bottom()));
            found.guides.push(Guide { from: top, to: bottom });
        }
        if let Some(line) = down {
            let both = placed.union(line.other);
            let (left, right) = (pos2(both.left(), line.at), pos2(both.right(), line.at));
            found.guides.push(Guide { from: left, to: right });
        }
        found
    }

    /// The nearest multiple of the grid.
    #[must_use]
    pub fn on_grid(value: f32) -> f32 {
        value + to_grid(value)
    }
}

/// The line of another shape that is near.
#[derive(Clone, Copy)]
struct Line {
    offset: f32,
    at: f32,
    other: Rect,
}

fn nearest(moving: Rect, others: &[Rect], reach: f32, lines: fn(Rect) -> [f32; 3]) -> Option<Line> {
    let mut best: Option<Line> = None;
    for other in others {
        for at in lines(*other) {
            for own in lines(moving) {
                let offset = at - own;
                let limit = best.map_or(reach, |line| line.offset.abs());
                if offset.abs() < limit {
                    best = Some(Line { offset, at, other: *other });
                }
            }
        }
    }
    best
}

fn to_grid(value: f32) -> f32 {
    (value / YuragiCanvas::SNAP).round() * YuragiCanvas::SNAP - value
}
