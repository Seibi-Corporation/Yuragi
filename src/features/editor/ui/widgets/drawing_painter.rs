use egui::epaint::{Vertex, WHITE_UV};
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape as Drawn, Stroke};

use super::super::super::data::models::{Paint, Shape};
use super::super::super::data::services::DrawingMesh;
use super::texture_painter::Cover;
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
        match paint {
            None => Self::from_palette(colors, zoom),
            Some(paint) if paint.follows_palette => {
                let of = |was: Option<[u8; 4]>, color: Color32| was.map(|_| color.to_array());
                // One that is only a line has the color that is seen best.
                let paint = Paint {
                    fill: of(
                        paint.fill,
                        if paint.line.is_some() { colors.fill } else { colors.outline },
                    ),
                    line: of(paint.line, colors.outline),
                    ..paint
                };
                Self::own(paint, zoom)
            }
            Some(paint) => Self::own(paint, zoom),
        }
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

    /// How much larger it is seen than it is.
    fn zoom_of(shape: &Shape, frame: Rect) -> f32 {
        frame.width() / shape.frame.width().max(1.0)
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
        let cover = Cover::of(painter, shape, frame, Self::zoom_of(shape, frame));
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
        if let Some(cover) = &cover {
            let vertices = flat.corners.iter().map(|at| Vertex {
                pos: place(at),
                uv: cover.at(frame.min + at.to_vec2() * frame.size()),
                color: cover.color,
            });
            painter.add(Mesh {
                vertices: vertices.collect(),
                indices: flat.triangles.clone(),
                texture_id: cover.id,
            });
        }
        let has_line = look.line.width > 0.0 && look.line.color != Color32::TRANSPARENT;
        for (line, is_closed) in &flat.lines {
            let points: Vec<_> = line.iter().map(place).collect();
            if has_line {
                paint_line(painter, &points, *is_closed, look.line);
            } else if *is_closed && look.fill != Color32::TRANSPARENT {
                // Triangles have hard edges: a thin line makes them soft.
                paint_line(painter, &points, true, Stroke::new(1.0, look.fill));
            }
        }
    }
}

/// A line whose sharp corners are round. Joined as the others, their points
/// would go far out.
fn paint_line(painter: &Painter, points: &[Pos2], is_closed: bool, stroke: Stroke) {
    // Two points on the same place say nothing of where the line goes.
    let mut points = points.to_vec();
    points.dedup_by(|one, before| one.distance(*before) < YuragiCanvas::SAME_PLACE);
    if points.len() < 2 {
        return;
    }
    let points = points.as_slice();
    let count = points.len();
    let is_sharp = |index: usize| {
        let (before, here) = (points[(index + count - 1) % count], points[index]);
        let after = points[(index + 1) % count];
        (here - before).normalized().dot((after - here).normalized()) < 0.0
    };
    let sharp: Vec<_> = (0..count)
        .filter(|index| (is_closed || (*index > 0 && *index + 1 < count)) && is_sharp(*index))
        .collect();
    let Some(first) = sharp.first().copied() else {
        let line = points.to_vec();
        painter.add(if is_closed {
            Drawn::closed_line(line, stroke)
        } else {
            Drawn::line(line, stroke)
        });
        return;
    };
    // From one sharp corner to the next, and around when it closes.
    let mut piece = Vec::new();
    let (start, steps) = if is_closed { (first, count + 1) } else { (0, count) };
    for step in 0..steps {
        let index = (start + step) % count;
        piece.push(points[index]);
        if sharp.contains(&index) {
            painter.circle_filled(points[index], stroke.width / 2.0, stroke.color);
            if piece.len() > 1 {
                painter.add(Drawn::line(std::mem::take(&mut piece), stroke));
                piece.push(points[index]);
            }
        }
    }
    if piece.len() > 1 {
        painter.add(Drawn::line(piece, stroke));
    }
}
