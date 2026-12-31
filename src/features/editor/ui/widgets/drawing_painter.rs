use egui::epaint::{Vertex, WHITE_UV};
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape as Drawn, Stroke};

use super::super::super::data::models::{Paint, Shape};
use super::super::super::data::services::DrawingMesh;
use crate::core::theme::{YuragiCanvas, YuragiSwatchColors, YuragiTheme};

/// Paints a figure made of points, with its holes.
pub struct DrawingPainter;

/// What fills it, and its line.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub fill: Color32,
    pub line: Stroke,
}

impl Look {
    /// The colors that it brought, or the ones of the palette.
    pub fn of(shape: &Shape, painter: &Painter, zoom: f32) -> Self {
        let colors = shape.swatch.colors(YuragiTheme::current(painter.ctx()));
        let paint = shape.drawing.as_ref().and_then(|drawing| drawing.paint());
        paint.map_or_else(|| Self::from_palette(colors, zoom), |paint| Self::own(paint, zoom))
    }

    fn from_palette(colors: YuragiSwatchColors, zoom: f32) -> Self {
        let line = Stroke::new(YuragiCanvas::OUTLINE * zoom.max(0.5), colors.outline);
        Self { fill: colors.fill, line }
    }

    fn own(paint: Paint, zoom: f32) -> Self {
        let color = |color: Option<[u8; 4]>| {
            color.map_or(Color32::TRANSPARENT, |[red, green, blue, solid]| {
                Color32::from_rgba_unmultiplied(red, green, blue, solid)
            })
        };
        let line = Stroke::new(paint.width * zoom, color(paint.line));
        Self { fill: color(paint.fill), line }
    }
}

impl DrawingPainter {
    /// Where it rests. Does nothing when the shape is not a drawing.
    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) {
        Self::paint_with(painter, shape, frame, Look::of(shape, painter, zoom), |place| place);
    }

    /// `change` moves each point of the screen, to turn it or bend it.
    pub fn paint_with(
        painter: &Painter,
        shape: &Shape,
        frame: Rect,
        look: Look,
        change: impl Fn(Pos2) -> Pos2,
    ) {
        let Some(drawing) = &shape.drawing else { return };
        let flat = DrawingMesh::of(drawing);
        let place = |at: &Pos2| change(frame.min + at.to_vec2() * frame.size());
        if look.fill != Color32::TRANSPARENT && !flat.triangles.is_empty() {
            let corners = flat.corners.iter();
            let vertices =
                corners.map(|at| Vertex { pos: place(at), uv: WHITE_UV, color: look.fill });
            painter.add(Mesh {
                vertices: vertices.collect(),
                indices: flat.triangles.clone(),
                ..Mesh::default()
            });
        }
        let has_line = look.line.width > 0.0 && look.line.color != Color32::TRANSPARENT;
        for (line, is_closed) in &flat.lines {
            let points: Vec<_> = line.iter().map(place).collect();
            if has_line {
                let is_closed = *is_closed;
                painter.add(if is_closed {
                    Drawn::closed_line(points, look.line)
                } else {
                    Drawn::line(points, look.line)
                });
            } else if *is_closed && look.fill != Color32::TRANSPARENT {
                // Triangles have hard edges: a thin line makes them soft.
                painter.add(Drawn::closed_line(points, Stroke::new(1.0, look.fill)));
            }
        }
    }
}
