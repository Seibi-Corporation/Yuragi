use egui::{Color32, Painter, Pos2, Rect, Shape as Drawing, Stroke, StrokeKind, pos2, vec2};

use super::super::super::super::data::models::ShapeKind;
use super::part_painter;
use super::uml_painter;
use crate::core::theme::{YuragiRadius, YuragiSwatchColors};

/// How many lines make half of the curve of a cylinder.
const CURVE_STEPS: u8 = 24;

/// Draws the figure of a shape in any place and size.
pub struct ShapePainter;

impl ShapePainter {
    /// `zoom` scales what is not in `frame`, as the round corners. `level` is
    /// the one of a part, from 0 to 100.
    pub fn paint(
        painter: &Painter,
        kind: ShapeKind,
        frame: Rect,
        colors: YuragiSwatchColors,
        outline: f32,
        zoom: f32,
        level: f32,
    ) {
        let stroke = Stroke::new(outline, colors.outline);
        let polygon = |points| {
            painter.add(Drawing::convex_polygon(points, colors.fill, stroke));
        };
        match kind {
            ShapeKind::Rectangle | ShapeKind::Cube => {
                painter.rect(frame, 0.0, colors.fill, stroke, StrokeKind::Middle);
            }
            ShapeKind::Rounded | ShapeKind::Story | ShapeKind::Tech | ShapeKind::Plan => {
                let radius = YuragiRadius::PANEL * zoom;
                painter.rect(frame, radius, colors.fill, stroke, StrokeKind::Middle);
            }
            ShapeKind::Ellipse => {
                painter.add(egui::epaint::EllipseShape {
                    center: frame.center(),
                    radius: frame.size() / 2.0,
                    fill: colors.fill,
                    stroke,
                    angle: 0.0,
                });
            }
            ShapeKind::Diamond => polygon(vec![
                frame.center_top(),
                frame.right_center(),
                frame.center_bottom(),
                frame.left_center(),
            ]),
            ShapeKind::Parallelogram => {
                let lean = vec2(lean(frame), 0.0);
                polygon(vec![
                    frame.left_top() + lean,
                    frame.right_top(),
                    frame.right_bottom() - lean,
                    frame.left_bottom(),
                ]);
            }
            ShapeKind::Triangle => {
                polygon(vec![frame.center_top(), frame.right_bottom(), frame.left_bottom()]);
            }
            ShapeKind::Cylinder => cylinder(painter, frame, colors.fill, stroke),
            // The photos and the drawings have their own painters.
            ShapeKind::Text | ShapeKind::Picture | ShapeKind::Drawing | ShapeKind::Chip => {}
            ShapeKind::Switch => part_painter::switch(painter, frame, colors, stroke, level),
            ShapeKind::Button => part_painter::button(painter, frame, colors, stroke, zoom),
            ShapeKind::Slider => part_painter::slider(painter, frame, colors, stroke, level),
            ShapeKind::Lamp => part_painter::lamp(painter, frame, colors, stroke, level),
            ShapeKind::Class
            | ShapeKind::Table
            | ShapeKind::Actor
            | ShapeKind::Package
            | ShapeKind::Note
            | ShapeKind::Start
            | ShapeKind::Finish
            | ShapeKind::Lifeline
            | ShapeKind::Hexagon
            | ShapeKind::Code
            | ShapeKind::Lane
            | ShapeKind::LaneDown => {
                uml_painter::figure(painter, kind, frame, colors, stroke, zoom);
            }
            ShapeKind::Meter => part_painter::meter(painter, frame, colors, stroke, level),
        }
    }
}

/// How far the top of a parallelogram goes to the right.
fn lean(frame: Rect) -> f32 {
    frame.height().min(frame.width()) / f32::from(4_u8)
}

fn cylinder(painter: &Painter, frame: Rect, fill: Color32, stroke: Stroke) {
    let depth = lean(frame) / 2.0;
    let top = frame.top() + depth;
    let bottom = frame.bottom() - depth;
    // Half of an ellipse, from right to left. `way` is down or up.
    let curve = |center: f32, way: f32| -> Vec<Pos2> {
        (0..=CURVE_STEPS)
            .map(|step| {
                let angle = std::f32::consts::PI * f32::from(step) / f32::from(CURVE_STEPS);
                pos2(
                    frame.center().x + angle.cos() * frame.width() / 2.0,
                    center + angle.sin() * depth * way,
                )
            })
            .collect()
    };
    let mut body = curve(bottom, 1.0);
    let mut lid = curve(top, -1.0);
    lid.reverse();
    body.extend(lid);
    painter.add(Drawing::convex_polygon(body, fill, stroke));
    painter.add(Drawing::line(curve(top, 1.0), stroke));
}
