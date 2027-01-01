use egui::epaint::{Mesh, WHITE_UV};
use egui::{Color32, Painter, Pos2, Rect, Shape as Drawing, Stroke, Vec2, emath::Rot2, vec2};

use super::super::super::super::data::models::{Shape, Trick, TrickKind};
use super::super::super::super::data::services::{Particle, ParticleShape, particles};
use crate::core::theme::{YuragiCanvas, YuragiColors, YuragiSwatch, YuragiTheme};

/// Sparks, papers, smoke and the rest, over a figure.
pub struct ParticlePainter;

impl ParticlePainter {
    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, trick: Trick) {
        let tones = tones(painter, shape, trick.kind);
        for one in particles(trick.kind, frame.size() / 2.0, trick.done) {
            let color = tones[one.tone % tones.len()].gamma_multiply(one.opacity);
            show(painter, &one, frame.center() + one.at, color);
        }
    }
}

fn tones(painter: &Painter, shape: &Shape, kind: TrickKind) -> Vec<Color32> {
    let theme = YuragiTheme::current(painter.ctx());
    let colors = |swatch: YuragiSwatch| swatch.colors(theme);
    match kind {
        TrickKind::Sparks | TrickKind::Stars => vec![
            colors(YuragiSwatch::Amber).glow,
            colors(YuragiSwatch::Vermilion).outline,
            colors(YuragiSwatch::Amber).outline,
        ],
        TrickKind::Confetti => [
            YuragiSwatch::Vermilion,
            YuragiSwatch::Amber,
            YuragiSwatch::Green,
            YuragiSwatch::Blue,
            YuragiSwatch::Crimson,
        ]
        .map(|swatch| colors(swatch).outline)
        .to_vec(),
        TrickKind::Splash | TrickKind::Bubbles => vec![colors(YuragiSwatch::Blue).outline],
        TrickKind::Dust => vec![shape.swatch.colors(theme).outline],
        _ => vec![YuragiColors::for_theme(theme).muted],
    }
}

fn show(painter: &Painter, one: &Particle, at: Pos2, color: Color32) {
    let turn = Rot2::from_angle(one.turn);
    let thin =
        Stroke::new(YuragiCanvas::SPARK * (one.size / YuragiCanvas::SPARK_SIZE).max(0.5), color);
    match one.shape {
        ParticleShape::Streak => {
            let tail = turn * vec2(one.size, 0.0);
            painter.line_segment([at - tail, at], thin);
        }
        ParticleShape::Dot => {
            painter.circle_filled(at, one.size, color);
        }
        ParticleShape::Ring => {
            painter.circle_stroke(at, one.size, Stroke::new(YuragiCanvas::SPARK, color));
        }
        ParticleShape::Paper => {
            // It turns in the air, so sometimes only its edge is seen.
            let side = vec2(one.size, one.size * one.turn.cos() * YuragiCanvas::PAPER);
            let corners = [vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0)];
            let points = corners.map(|corner| at + turn * (corner * side)).to_vec();
            painter.add(Drawing::convex_polygon(points, color, Stroke::NONE));
        }
        ParticleShape::Star => star(painter, at, one.size, turn, color),
        ParticleShape::Puff => puff(painter, at, one.size, color),
    }
}

/// With four points and thin sides.
fn star(painter: &Painter, at: Pos2, size: f32, turn: Rot2, color: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(at, color);
    const POINTS: u16 = 8;
    for index in 0..POINTS {
        let angle = f32::from(index) / f32::from(POINTS) * std::f32::consts::TAU;
        let far = if index % 2 == 0 { size } else { size * YuragiCanvas::STAR_WAIST };
        mesh.colored_vertex(at + turn * (Vec2::angled(angle) * far), color);
    }
    for index in 0..u32::from(POINTS) {
        mesh.add_triangle(0, index + 1, (index + 1) % u32::from(POINTS) + 1);
    }
    painter.add(mesh);
}

/// Full in the middle and nothing at its edge.
fn puff(painter: &Painter, at: Pos2, size: f32, color: Color32) {
    let mut mesh = Mesh::default();
    mesh.vertices.push(egui::epaint::Vertex { pos: at, uv: WHITE_UV, color });
    const POINTS: u16 = 20;
    for index in 0..POINTS {
        let angle = f32::from(index) / f32::from(POINTS) * std::f32::consts::TAU;
        mesh.colored_vertex(at + Vec2::angled(angle) * size, Color32::TRANSPARENT);
    }
    for index in 0..u32::from(POINTS) {
        mesh.add_triangle(0, index + 1, (index + 1) % u32::from(POINTS) + 1);
    }
    painter.add(mesh);
}
