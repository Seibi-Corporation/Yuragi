//! Goes over what is already painted as a hand would: the edges tremble, and
//! they are drawn twice.

use egui::epaint::{CircleShape, EllipseShape, PathShape, PathStroke, RectShape};
use egui::layers::ShapeIdx;
use egui::{Color32, Painter, Pos2, Shape as Drawing, Stroke, Vec2, vec2};

use super::super::super::super::data::models::ShapeKind;
use super::super::super::super::data::services::Outline;
use crate::core::theme::YuragiHand;

/// The same number always trembles in the same way.
pub struct HandPainter {
    pub seed: u32,
    pub zoom: f32,
}

impl HandPainter {
    /// Draws, and then goes over it. In the usual style it only draws.
    pub fn over<R>(&self, painter: &Painter, draw: impl FnOnce() -> R) -> R {
        let ctx = painter.ctx();
        if !YuragiHand::is_on(ctx) {
            return draw();
        }
        let layer = painter.layer_id();
        let first = ctx.graphics_mut(|graphics| graphics.entry(layer).next_idx());
        let answer = draw();
        ctx.graphics_mut(|graphics| {
            let list = graphics.entry(layer);
            for index in first.0..list.next_idx().0 {
                list.mutate_shape(ShapeIdx(index), |one| {
                    let was = std::mem::replace(&mut one.shape, Drawing::Noop);
                    one.shape = self.drawn(was);
                });
            }
        });
        answer
    }

    fn drawn(&self, shape: Drawing) -> Drawing {
        match shape {
            Drawing::Vec(all) => Drawing::Vec(all.into_iter().map(|one| self.drawn(one)).collect()),
            Drawing::LineSegment { points, stroke } => self.line(&points, false, stroke),
            Drawing::Rect(rect) if self.is_large(rect.rect.size()) && rect.brush.is_none() => {
                let RectShape { rect, corner_radius, fill, stroke, .. } = rect;
                let round = f32::from(corner_radius.average().round() as u8);
                let edge = if round > 0.0 {
                    Outline::round(rect, round).points().to_vec()
                } else {
                    let corners = [
                        rect.left_top(),
                        rect.right_top(),
                        rect.right_bottom(),
                        rect.left_bottom(),
                    ];
                    corners.to_vec()
                };
                self.figure(&edge, fill, stroke)
            }
            Drawing::Ellipse(one) if self.is_large(one.radius * 2.0) => {
                let EllipseShape { center, radius, fill, stroke, .. } = one;
                self.figure(&round(center, radius), fill, stroke)
            }
            Drawing::Circle(one) if self.is_large(Vec2::splat(one.radius * 2.0)) => {
                let CircleShape { center, radius, fill, stroke } = one;
                self.figure(&round(center, Vec2::splat(radius)), fill, stroke)
            }
            Drawing::Path(path) => self.path(path),
            other => other,
        }
    }

    fn is_large(&self, size: Vec2) -> bool {
        size.min_elem() >= YuragiHand::LEAST * self.zoom
    }

    fn path(&self, path: PathShape) -> Drawing {
        let egui::epaint::ColorMode::Solid(color) = path.stroke.color else {
            return Drawing::Path(path);
        };
        let long: f32 = path.points.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        if long < YuragiHand::LEAST * 2.0 * self.zoom {
            return Drawing::Path(path);
        }
        let stroke = Stroke::new(path.stroke.width, color);
        if path.closed {
            self.figure(&path.points, path.fill, stroke)
        } else {
            self.line(&path.points, false, stroke)
        }
    }

    /// What fills it, and its edge.
    fn figure(&self, edge: &[Pos2], fill: Color32, stroke: Stroke) -> Drawing {
        let mut all = Vec::new();
        if fill != Color32::TRANSPARENT {
            let points = self.trembling(edge, true, 0);
            all.push(Drawing::Path(PathShape {
                points,
                closed: true,
                fill,
                stroke: PathStroke::NONE,
            }));
        }
        all.push(self.line(edge, true, stroke));
        Drawing::Vec(all)
    }

    fn line(&self, points: &[Pos2], is_closed: bool, stroke: Stroke) -> Drawing {
        if stroke.is_empty() {
            return Drawing::Noop;
        }
        let pen = Stroke::new(stroke.width * YuragiHand::PEN, stroke.color);
        let times = (0..YuragiHand::TIMES).map(|time| {
            let points = self.trembling(points, is_closed, time);
            Drawing::line(points, pen)
        });
        Drawing::Vec(times.collect())
    }

    /// Goes along with little steps, each one a little beside. It is the same
    /// for the same length, so nothing trembles when the view moves.
    fn trembling(&self, points: &[Pos2], is_closed: bool, time: u32) -> Vec<Pos2> {
        let step = YuragiHand::STEP * self.zoom;
        let close = points.first().copied().filter(|_| is_closed);
        let all: Vec<_> = points.iter().copied().chain(close).collect();
        let mut done = Vec::new();
        let mut along = 0.0;
        let mut add = |place: Pos2, along: f32| {
            let along = along / (YuragiHand::WAVE * self.zoom);
            let away = |side: u32| {
                smooth(along, self.seed.wrapping_mul(SIDES).wrapping_add(time * 2 + side))
            };
            done.push(place + vec2(away(0), away(1)) * YuragiHand::AWAY * self.zoom);
        };
        for pair in all.windows(2) {
            let long = pair[0].distance(pair[1]);
            let count = (long / step).ceil().max(1.0) as usize;
            for index in 0..count {
                let part = index as f32 / count as f32;
                add(pair[0].lerp(pair[1], part), along + long * part);
            }
            along += long;
        }
        if let Some(last) = all.last() {
            add(*last, along);
        }
        done
    }
}

/// The points around a circle or an ellipse.
fn round(center: Pos2, radius: Vec2) -> Vec<Pos2> {
    let frame = egui::Rect::from_center_size(center, radius * 2.0);
    Outline::of(ShapeKind::Ellipse, frame, 1.0).points().to_vec()
}

/// From -1 to 1, without jumps.
fn smooth(along: f32, seed: u32) -> f32 {
    let (whole, part) = (along.floor(), along.fract());
    let part = part * part * (1.0 + 2.0 * (1.0 - part));
    let at = |place: f32| {
        let place = place as u32;
        // Mixes its bits until nothing of its order is left.
        let mut bits = place.wrapping_mul(MIX[0]) ^ seed.wrapping_mul(MIX[1]);
        bits = (bits ^ (bits >> 15)).wrapping_mul(MIX[2]);
        bits ^= bits >> 13;
        (bits % PARTS) as f32 / (PARTS / 2) as f32 - 1.0
    };
    egui::lerp(at(whole)..=at(whole + 1.0), part)
}

const MIX: [u32; 3] = [0x9E37_79B1, 0x85EB_CA77, 0xC2B2_AE3D];
const PARTS: u32 = 4096;
/// The numbers that each thing takes, so that no two go together.
const SIDES: u32 = 8;
