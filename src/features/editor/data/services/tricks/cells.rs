use egui::{Vec2, vec2};

use super::super::super::models::TrickKind;
use super::chance;

/// A piece of a figure before it moves. Every place is measured from the middle
/// of the figure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    pub corners: [Vec2; 4],
    pub center: Vec2,
    pub column: usize,
    pub row: usize,
    /// From 0 to 1, different in each one.
    pub chance: f32,
}

/// How a figure is cut.
pub struct Cells;

impl Cells {
    /// `half` is half of the size of the figure with all that it draws.
    #[must_use]
    pub fn of(kind: TrickKind, half: Vec2) -> Vec<Cell> {
        let (columns, rows, is_broken) = match kind {
            TrickKind::Explode => (8, 6, true),
            TrickKind::Crumble => (9, 7, true),
            TrickKind::Pixels => (14, 9, false),
            TrickKind::Evaporate | TrickKind::Wind => (18, 12, false),
            TrickKind::Blinds => (1, 6, false),
            TrickKind::Glitch => (1, 14, false),
            // These bend, and more cells make a rounder bend.
            TrickKind::Ripple | TrickKind::Melt | TrickKind::Fold | TrickKind::Unroll => {
                (24, 14, false)
            }
            _ => (18, 18, false),
        };
        let knot = |column: usize, row: usize| {
            let along = vec2(column as f32 / columns as f32, row as f32 / rows as f32);
            // Inside, a broken figure has no straight lines.
            let is_edge = [column == 0 || column == columns, row == 0 || row == rows];
            let shake = |axis: usize, many: usize| {
                if !is_broken || is_edge[axis] {
                    return 0.0;
                }
                (chance(column * 31 + axis, row) - 0.5) * 0.62 / many as f32
            };
            let along = along + vec2(shake(0, columns), shake(1, rows));
            (along * 2.0 - Vec2::splat(1.0)) * half
        };
        let mut cells = Vec::with_capacity(columns * rows);
        for row in 0..rows {
            for column in 0..columns {
                let corners = [
                    knot(column, row),
                    knot(column + 1, row),
                    knot(column + 1, row + 1),
                    knot(column, row + 1),
                ];
                let center = corners.iter().fold(Vec2::ZERO, |sum, one| sum + *one) / 4.0;
                let chance = chance(column + 101, row + 7);
                cells.push(Cell { corners, center, column, row, chance });
            }
        }
        cells
    }
}
