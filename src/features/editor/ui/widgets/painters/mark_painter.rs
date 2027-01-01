use std::f32::consts::{PI, TAU};

use egui::{Color32, Painter, Pos2, Rect, Stroke, Vec2, pos2, vec2};

use super::super::super::super::data::models::{Shape, Trick, TrickKind};
use super::super::super::super::data::services::Outline;
use crate::core::theme::{YuragiCanvas, YuragiColors, YuragiMotion, YuragiSwatch, YuragiTheme};

/// What a person draws over something to say "look here".
pub struct MarkPainter;

impl MarkPainter {
    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32, trick: Trick) {
        let theme = YuragiTheme::current(painter.ctx());
        let color = YuragiSwatch::Vermilion.colors(theme).outline;
        let wide = YuragiCanvas::MARK * zoom.max(0.5);
        let done = trick.done;
        // It is drawn, it stays for a while, and it goes away.
        let [drawn, gone] = YuragiMotion::MARKED;
        let along = (done / drawn).clamp(0.0, 1.0);
        let along = 1.0 - (1.0 - along).powi(2);
        let seen = 1.0 - ((done - gone) / (1.0 - gone)).clamp(0.0, 1.0);
        match trick.kind {
            TrickKind::Ring => ring(painter, shape, frame, zoom, done, color),
            TrickKind::Glow => {
                let color = YuragiColors::for_theme(theme).selection;
                glow(painter, shape, frame, zoom, done, color);
            }
            TrickKind::Underline => {
                let below = wide * 2.0;
                let line = |at: f32| {
                    // By hand, it is never all straight.
                    let bend = (at * TAU).sin() * wide * 0.5 + (at * PI).sin() * wide;
                    pos2(egui::lerp(frame.x_range(), at), frame.bottom() + below + bend)
                };
                by_hand(painter, line, along, wide, color.gamma_multiply(seen));
            }
            TrickKind::Circle => {
                let half = frame.size() / 2.0 * std::f32::consts::SQRT_2 + Vec2::splat(wide);
                let line = |at: f32| {
                    // It goes past where it began, a little farther out.
                    let angle = at * TAU * YuragiCanvas::LOOP - PI * 0.5;
                    frame.center()
                        + Vec2::angled(angle) * half * (1.0 + at * YuragiCanvas::LOOP_OUT)
                };
                by_hand(painter, line, along, wide, color.gamma_multiply(seen));
            }
            TrickKind::Rays => rays(painter, frame, wide, done, color),
            _ => {}
        }
    }
}

fn by_hand(painter: &Painter, line: impl Fn(f32) -> Pos2, along: f32, wide: f32, color: Color32) {
    const POINTS: u8 = 64;
    let points = (0..=POINTS).map(|index| line(along * f32::from(index) / f32::from(POINTS)));
    let points: Vec<_> = points.collect();
    for end in [points.first(), points.last()].into_iter().flatten() {
        painter.circle_filled(*end, wide / 2.0, color);
    }
    painter.line(points, Stroke::new(wide, color));
}

/// Two rings that open from its edge.
fn ring(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32, done: f32, color: Color32) {
    for late in [0.0, YuragiMotion::SECOND_RING] {
        let along = ((done - late) / (1.0 - late)).clamp(0.0, 1.0);
        if along <= 0.0 {
            continue;
        }
        let quick = 1.0 - (1.0 - along).powi(2);
        let away = quick * YuragiCanvas::RING * zoom;
        let mut points = Outline::of_shape(shape, frame.expand(away), zoom).points().to_vec();
        points.extend(points.first().copied());
        let wide = YuragiCanvas::MARK * zoom.max(0.5) * (1.0 - along);
        painter.line(points, Stroke::new(wide, color.gamma_multiply(1.0 - along)));
    }
}

/// A light around it that comes and goes.
fn glow(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32, done: f32, color: Color32) {
    let light = (done * PI).sin();
    const LINES: u8 = 8;
    for line in 1..=LINES {
        let far = f32::from(line) / f32::from(LINES);
        let away = far * YuragiCanvas::GLOW * zoom;
        let mut points = Outline::of_shape(shape, frame.expand(away), zoom).points().to_vec();
        points.extend(points.first().copied());
        let wide = YuragiCanvas::GLOW * zoom / f32::from(LINES) * 2.0;
        painter.line(points, Stroke::new(wide, color.gamma_multiply(light * (1.0 - far) / 2.0)));
    }
}

/// Short lines all around, as in a comic.
fn rays(painter: &Painter, frame: Rect, wide: f32, done: f32, color: Color32) {
    const RAYS: u8 = 14;
    let half = frame.size() / 2.0 * std::f32::consts::SQRT_2;
    let quick = 1.0 - (1.0 - done).powi(2);
    let long = YuragiCanvas::RAY * wide;
    let (from, to) = (quick * quick * long, quick * long);
    for index in 0..RAYS {
        let way = Vec2::angled(f32::from(index) / f32::from(RAYS) * TAU);
        let edge = frame.center() + way * half + way * vec2(wide, wide);
        let ends = [edge + way * from, edge + way * to];
        painter.line_segment(ends, Stroke::new(wide, color.gamma_multiply(1.0 - done * done)));
    }
}
