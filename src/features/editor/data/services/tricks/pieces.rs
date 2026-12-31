use std::f32::consts::{PI, TAU};

use egui::{Vec2, emath::Rot2, vec2};

use super::super::super::models::{Trick, TrickKind};
use super::{Cell, between, chance};

/// How a cell is at a moment.
pub struct Piece {
    cell: Cell,
    half: Vec2,
    kind: TrickKind,
    done: f32,
    /// How far it is of being whole, for the ones that go one after another.
    away: f32,
    pub opacity: f32,
}

/// A cell of a figure while it does a trick. When it is done, everything is
/// where it was.
#[must_use]
pub fn piece(trick: Trick, cell: Cell, half: Vec2) -> Piece {
    let Trick { kind, done, .. } = trick;
    let out = 1.0 - done;
    // Where it is: 0 at the left or up, 1 at the right or down.
    let along = (cell.center / half.max(Vec2::splat(1.0)) + Vec2::splat(1.0)) / 2.0;
    // Some go first, and all have time to end.
    let after = |turn: f32, long: f32| {
        let start = turn.clamp(0.0, 1.0) * (1.0 - long);
        ((out - start) / long).clamp(0.0, 1.0)
    };
    let (away, opacity) = match kind {
        TrickKind::Explode => (out, 1.0 - between(0.45, 0.95, out)),
        TrickKind::Crumble => {
            let away = after((1.0 - along.y) * 0.8 + cell.chance * 0.2, 0.5);
            (away, 1.0 - between(0.55, 1.0, away))
        }
        TrickKind::Pixels => {
            let away = after(cell.chance, 0.35);
            (away, 1.0 - between(0.6, 1.0, away))
        }
        TrickKind::Evaporate => {
            let away = after(along.y * 0.75 + cell.chance * 0.25, 0.45);
            (away, 1.0 - between(0.2, 1.0, away))
        }
        TrickKind::Wind => {
            let away = after((1.0 - along.x) * 0.75 + cell.chance * 0.25, 0.45);
            (away, 1.0 - between(0.4, 1.0, away))
        }
        TrickKind::Blinds => {
            let away = after(along.y * 0.6, 0.6);
            (away, if away >= 1.0 { 0.0 } else { 1.0 })
        }
        TrickKind::Melt => (out, 1.0 - between(0.7, 1.0, out)),
        TrickKind::Twist | TrickKind::Fold => (out, between(0.0, 0.3, done)),
        TrickKind::Unroll => (out, between(0.0, 0.08, done)),
        _ => (out, 1.0),
    };
    Piece { cell, half, kind, done, away, opacity }
}

impl Piece {
    /// It let go of the others: how much, from 0 to 1.
    #[must_use]
    pub const fn loose(&self) -> f32 {
        match self.kind {
            TrickKind::Explode
            | TrickKind::Crumble
            | TrickKind::Pixels
            | TrickKind::Evaporate
            | TrickKind::Wind => self.away,
            _ => 0.0,
        }
    }

    /// Where a point of the cell goes.
    #[must_use]
    pub fn at(&self, point: Vec2) -> Vec2 {
        let Self { cell, half, away, .. } = self;
        let away = *away;
        let turned = |angle: f32, size: f32| Rot2::from_angle(angle) * (point - cell.center) * size;
        // While something only moves, it is at rest at both ends.
        let swell = (self.done * PI).sin();
        let part = point / half.max(Vec2::splat(1.0));
        match self.kind {
            TrickKind::Explode => {
                let way = cell.center / half.max(Vec2::splat(1.0));
                let lean = vec2(chance(cell.row, cell.column), cell.chance) - Vec2::splat(0.5);
                let far = half.length() * (0.7 + cell.chance);
                let away = 1.0 - (1.0 - away).powi(2);
                let fall = vec2(0.0, half.length() * 0.9 * away * away);
                let shift = (way + lean * 0.9) * far * away + fall;
                cell.center
                    + shift
                    + turned((cell.chance - 0.5) * TAU * 1.4 * away, 1.0 - away * 0.45)
            }
            TrickKind::Crumble => {
                let fall = away * away * (half.y * 2.6 + half.length() * 0.4);
                let side = (cell.chance - 0.5) * half.x * 0.5 * away;
                cell.center
                    + vec2(side, fall)
                    + turned((cell.chance - 0.5) * PI * away, 1.0 - away * 0.3)
            }
            TrickKind::Pixels => cell.center + (point - cell.center) * (1.0 - away),
            TrickKind::Evaporate => {
                let up = away * half.y * (1.4 + cell.chance);
                let sway = (away * TAU + cell.chance * TAU).sin() * half.x * 0.12 * away;
                cell.center + vec2(sway, -up) + turned(0.0, 1.0 - away * 0.6)
            }
            TrickKind::Wind => {
                let far = away * away * half.x * (2.2 + cell.chance);
                let lift = (away * PI * 1.5 + cell.chance * 2.0).sin() * half.y * 0.5 * away;
                cell.center + vec2(far, -lift) + turned(away * cell.chance * PI, 1.0 - away * 0.5)
            }
            TrickKind::Blinds => {
                vec2(point.x, cell.center.y + (point.y - cell.center.y) * (1.0 - away))
            }
            TrickKind::Glitch => {
                let beat = (self.done * 14.0).floor() as usize;
                let jump = chance(cell.row, beat) - 0.5;
                let jump = if chance(beat, cell.row) > 0.45 { jump } else { 0.0 };
                point + vec2(jump * half.x * 0.5 * swell, 0.0)
            }
            TrickKind::Ripple => {
                let wave = (part.x * PI * 1.5 - self.done * TAU * 2.0).sin();
                point + vec2(0.0, wave * half.y * 0.32 * swell)
            }
            TrickKind::Melt => {
                // The floor stays, and the rest comes down on it.
                let low = half.y - (half.y - point.y) * (1.0 - away * 0.86);
                let depth = (1.0 + part.y) / 2.0;
                let wide = 1.0 + away * 0.55 * depth;
                let drip = (part.x * 9.0 + 1.3).sin().max(0.0) * away * half.y * 0.35 * depth;
                vec2(point.x * wide, low + drip)
            }
            TrickKind::Twist => {
                let near = (1.0 - part.length() / std::f32::consts::SQRT_2).max(0.0);
                let angle = away * away * TAU * (0.35 + near);
                Rot2::from_angle(angle) * point * (1.0 - away * away)
            }
            TrickKind::Unroll => {
                // What is not open yet is a roll at the edge.
                let edge = -half.x + 2.0 * half.x * self.done;
                let roll = half.y * 0.18 * between(0.0, 0.2, away);
                let beyond = point.x - edge;
                if beyond <= 0.0 {
                    return point;
                }
                let angle = (beyond / roll.max(1.0)).min(TAU);
                vec2(edge + angle.sin() * roll, point.y - (1.0 - angle.cos()) * roll * 0.35)
            }
            TrickKind::Fold => {
                // Like a paper with three folds.
                let fold = (part.x + 1.0) * 3.0;
                let up = 1.0 - (fold.rem_euclid(2.0) - 1.0).abs();
                let flat = (away * PI / 2.0).cos();
                vec2(point.x * flat, point.y + (up - 0.5) * half.y * 0.6 * (away * PI).sin())
            }
            _ => point,
        }
    }
}
