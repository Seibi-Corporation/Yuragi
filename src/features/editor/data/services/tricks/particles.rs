use std::f32::consts::{PI, TAU};

use egui::{Vec2, vec2};

use super::super::super::models::TrickKind;
use super::{between, chance};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticleShape {
    /// A line to where it goes.
    Streak,
    Dot,
    /// A circle with nothing inside.
    Ring,
    Paper,
    Star,
    /// Soft, without an edge.
    Puff,
}

/// Something that came out of a figure, measured from its middle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub at: Vec2,
    pub shape: ParticleShape,
    pub size: f32,
    pub turn: f32,
    pub opacity: f32,
    /// Which of the colors of its kind.
    pub tone: usize,
}

/// All of them at a moment, from 0 to 1. At both ends there are none.
#[must_use]
pub fn particles(kind: TrickKind, half: Vec2, done: f32) -> Vec<Particle> {
    let count = match kind {
        TrickKind::Sparks => 34,
        TrickKind::Confetti => 60,
        TrickKind::Smoke => 16,
        TrickKind::Dust => 22,
        TrickKind::Splash => 26,
        TrickKind::Stars => 14,
        TrickKind::Bubbles => 18,
        _ => 0,
    };
    let unit = (half.min_elem() * 0.5).clamp(12.0, 60.0);
    let all = (0..count).filter_map(|index| one(kind, half, unit, done, index, count));
    all.collect()
}

fn one(
    kind: TrickKind,
    half: Vec2,
    unit: f32,
    done: f32,
    index: usize,
    count: usize,
) -> Option<Particle> {
    let [a, b, c] = [chance(index, 3), chance(index, 17), chance(index, 71)];
    // Each one lives a part of the time.
    let (born, long) = match kind {
        TrickKind::Smoke | TrickKind::Bubbles => (a * 0.45, 0.5),
        TrickKind::Stars => (a * 0.4, 0.55),
        TrickKind::Sparks => (a * 0.12, 0.45 + b * 0.4),
        _ => (a * 0.08, 0.75 + b * 0.15),
    };
    let age = (done - born) / long;
    if !(0.0..1.0).contains(&age) {
        return None;
    }
    let share = index as f32 / count as f32;
    let around = share * TAU + (b - 0.5) * 0.5;
    let way = vec2(around.cos(), around.sin());
    let quick = 1.0 - (1.0 - age).powi(2);
    let gone = 1.0 - between(0.55, 1.0, age);
    let shown = between(0.0, 0.08, age) * gone;
    let particle = |at: Vec2, shape, size: f32, turn: f32, opacity: f32| Particle {
        at,
        shape,
        size,
        turn,
        opacity,
        tone: index,
    };
    Some(match kind {
        TrickKind::Sparks => {
            let far = unit * (1.6 + 2.6 * c);
            let fall = vec2(0.0, unit * 1.8 * age * age);
            let at = way * half * 0.95 + way * far * quick + fall;
            // It looks to where it goes, and it falls more and more.
            let speed = way * far * 2.0 * (1.0 - age) + vec2(0.0, unit * 3.6 * age);
            particle(
                at,
                ParticleShape::Streak,
                unit * 0.42 * (1.0 - age * 0.7),
                speed.angle(),
                shown,
            )
        }
        TrickKind::Confetti => {
            let lean = (b - 0.5) * PI * 0.9;
            let up = vec2(lean.sin(), -lean.cos()) * unit * (4.0 + 4.5 * c);
            let fall = vec2(0.0, unit * 9.0 * age * age);
            let sway = vec2((age * TAU * 2.0 + a * TAU).sin() * unit * 0.4 * age, 0.0);
            let start = vec2((share - 0.5) * half.x, half.y * 0.4);
            let turn = age * TAU * (1.0 + c * 2.0) + a * TAU;
            particle(
                start + up * quick + fall + sway,
                ParticleShape::Paper,
                unit * 0.2,
                turn,
                shown,
            )
        }
        TrickKind::Smoke => {
            let start = vec2((b - 0.5) * half.x * 1.4, half.y * (0.6 - c * 0.5));
            let sway = (age * PI + a * TAU).sin() * unit * 0.5;
            let up = vec2(sway, -(half.y * 1.2 + unit * 2.4) * age);
            let size = unit * (0.5 + 1.1 * age);
            particle(
                start + up,
                ParticleShape::Puff,
                size,
                0.0,
                between(0.0, 0.25, age) * (1.0 - age),
            )
        }
        TrickKind::Dust => {
            let side = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
            let start = vec2(side * half.x * (0.5 + 0.5 * c), half.y);
            let shift =
                vec2(side * unit * (0.8 + 2.0 * b) * quick, -unit * c * quick * (1.0 - age * 0.4));
            let size = unit * (0.16 + 0.3 * age) * (0.6 + a * 0.6);
            particle(start + shift, ParticleShape::Puff, size, 0.0, shown)
        }
        TrickKind::Splash => {
            let lean = (b - 0.5) * PI * 1.1;
            let up = vec2(lean.sin() * 2.6, -lean.cos() * 3.6) * unit * (0.6 + 0.7 * c);
            let fall = vec2(0.0, unit * 5.4 * age * age);
            let start = vec2((share - 0.5) * half.x * 1.5, -half.y * 0.8);
            let size = unit * 0.13 * (1.0 + c);
            particle(start + up * age * 1.6 + fall, ParticleShape::Dot, size, 0.0, shown)
        }
        TrickKind::Stars => {
            let at = way * (half + Vec2::splat(unit * 0.4 + unit * 0.9 * age));
            let size = unit * 0.36 * (age * PI).sin() * (0.7 + c * 0.6);
            particle(at, ParticleShape::Star, size, age * PI * 0.5 + a, shown)
        }
        TrickKind::Bubbles => {
            let start = vec2((b - 0.5) * half.x * 1.7, half.y * (0.9 - c * 0.8));
            let sway = (age * TAU + a * TAU).sin() * unit * 0.25;
            let up = vec2(sway, -(half.y + unit * 2.2) * age);
            let size = unit * (0.12 + 0.2 * c) * between(0.0, 0.3, age);
            particle(start + up, ParticleShape::Ring, size, 0.0, shown)
        }
        _ => return None,
    })
}
