use egui::epaint::{Vertex, WHITE_UV};
use egui::{Color32, Mesh, Painter, Pos2, Rect, Shape as Drawn, Stroke, Vec2};
use kurbo::BezPath;

use super::super::super::super::data::models::{Fade, Paint, Shape};
use super::super::super::super::data::services::{DrawingMesh, seen_paint, to_path};
use super::super::written::math_painter::MathPainter;
use super::round_fade::RoundFade;
use super::texture_painter::Cover;
use crate::core::sheet::{Ink, Way};
use crate::core::theme::{YuragiCanvas, YuragiTheme};

/// Paints a figure made of points, with its holes.
pub struct DrawingPainter;

/// What fills it, and its line.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub fill: Color32,
    /// The fill goes to another color.
    pub fade: Option<([u8; 4], Fade)>,
    pub line: Stroke,
}

impl Look {
    /// The colors that it brought, or the ones of the palette.
    pub fn of(shape: &Shape, painter: &Painter, zoom: f32) -> Self {
        let theme = YuragiTheme::current(painter.ctx());
        let look = Self::own(seen_paint(shape, theme), zoom);
        let has_own = shape.drawing.as_ref().is_some_and(|drawing| drawing.paint().is_some());
        // From very far, the line of the palette is still seen.
        let width = if has_own { look.line.width } else { YuragiCanvas::OUTLINE * zoom.max(0.5) };
        Self { line: Stroke::new(width, look.line.color), ..look }
    }

    fn own(paint: Paint, zoom: f32) -> Self {
        let color = |color: Option<[u8; 4]>| color.map_or(Color32::TRANSPARENT, solid);
        let line = Stroke::new(paint.width * zoom, color(paint.line));
        Self { fill: color(paint.fill), fade: paint.fill.zip(paint.fade), line }
    }
}

/// The way from one look to another when any of them goes from color to color.
pub fn mixed_fade(was: Look, now: Look, part: f32) -> Option<([u8; 4], Fade)> {
    let other = was.fade.or(now.fade)?.1;
    let of = |look: Look| {
        look.fade.unwrap_or_else(|| {
            let fill = look.fill.to_srgba_unmultiplied();
            (fill, Fade { to: fill, ..other })
        })
    };
    let (was, now) = (of(was), of(now));
    let mix = |from, to| solid(from).lerp_to_gamma(solid(to), part).to_srgba_unmultiplied();
    let degrees = egui::lerp(was.1.degrees..=now.1.degrees, part);
    Some((mix(was.0, now.0), Fade { to: mix(was.1.to, now.1.to), degrees, round: now.1.round }))
}

/// A color of a file, as it is painted.
pub fn solid([red, green, blue, solid]: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(red, green, blue, solid)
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
        if let Some(formula) = MathPainter::of(painter, drawing, frame, look) {
            formula.paint(&change);
            cover_mesh(painter, shape, frame, change);
            return;
        }
        if Way::is_used(painter.ctx()) {
            paint_way(painter, shape, frame, look);
            return;
        }
        let flat = DrawingMesh::of(drawing);
        let place = |at: &Pos2| change(frame.min + at.to_vec2() * frame.size());
        let color = |at: &Pos2| {
            look.fade.map_or(look.fill, |(from, fade)| solid(fade.at(from, at.to_vec2())))
        };
        let has_fill = look.fill != Color32::TRANSPARENT || look.fade.is_some();
        if has_fill && !flat.triangles.is_empty() {
            let corners = flat.corners.iter();
            // Inside of a round one there are no corners to take the colors from.
            let round = look.fade.and_then(|(from, fade)| RoundFade::of(painter.ctx(), from, fade));
            let vertices = corners.map(|at| match &round {
                Some(round) => Vertex { pos: place(at), uv: round.at(*at), color: round.color() },
                None => Vertex { pos: place(at), uv: WHITE_UV, color: color(at) },
            });
            painter.add(Mesh {
                vertices: vertices.collect(),
                indices: flat.triangles.clone(),
                texture_id: round.as_ref().map_or_else(Default::default, RoundFade::id),
            });
        }
        cover_mesh(painter, shape, frame, &change);
        let has_line = look.line.width > 0.0 && look.line.color != Color32::TRANSPARENT;
        for (line, is_closed) in &flat.lines {
            let points: Vec<_> = line.iter().map(place).collect();
            if has_line {
                paint_line(painter, &points, *is_closed, look.line);
            } else if *is_closed && look.fade.is_some() {
                let ends = line.iter().zip(line.iter().cycle().skip(1));
                for (pair, (from, to)) in points.iter().zip(points.iter().cycle().skip(1)).zip(ends)
                {
                    let thin = Stroke::new(1.0, color(&from.lerp(*to, 0.5)));
                    painter.line_segment([*pair.0, *pair.1], thin);
                }
            } else if *is_closed && has_fill {
                // Triangles have hard edges: a thin line makes them soft.
                paint_line(painter, &points, true, Stroke::new(1.0, look.fill));
            }
        }
    }
}

/// The same with its real curves, for who writes it in a file.
fn paint_way(painter: &Painter, shape: &Shape, frame: Rect, look: Look) {
    let Some(drawing) = &shape.drawing else { return };
    let mut path = BezPath::new();
    let mut lines = BezPath::new();
    for contour in drawing.placed(frame) {
        let to = if contour.is_closed { &mut path } else { &mut lines };
        to.extend(to_path(&contour));
    }
    let fill = match look.fade {
        Some((from, Fade { to, round: Some(middle), .. })) => Some(Ink::Round {
            middle: frame.min + Vec2::from(middle) * frame.size(),
            reach: frame.size() * Fade::reach(middle),
            colors: [solid(from), solid(to)],
        }),
        Some((from, fade)) => Some(Ink::Fade {
            ends: fade.ends().map(|end| frame.min + end * frame.size()),
            colors: [solid(from), solid(fade.to)],
        }),
        None => (look.fill != Color32::TRANSPARENT).then_some(Ink::Flat(look.fill)),
    };
    let has_line = look.line.width > 0.0 && look.line.color != Color32::TRANSPARENT;
    let line = has_line.then_some(look.line);
    let way = |path, fill, line| Way { path, fill, line, is_round: true };
    // What covers it goes between the two.
    let cover = Cover::of(painter, shape, frame, DrawingPainter::zoom_of(shape, frame));
    if cover.is_some() {
        way(path.clone(), fill, None).paint(painter);
        cover_mesh(painter, shape, frame, |place| place);
        way(path, None, line).paint(painter);
    } else {
        way(path, fill, line).paint(painter);
    }
    way(lines, None, line).paint(painter);
}

/// The photo or the material that it is made of.
fn cover_mesh(painter: &Painter, shape: &Shape, frame: Rect, place: impl Fn(Pos2) -> Pos2) {
    let Some(drawing) = &shape.drawing else { return };
    let cover = Cover::of(painter, shape, frame, DrawingPainter::zoom_of(shape, frame));
    let Some(cover) = cover else { return };
    let flat = DrawingMesh::of(drawing);
    let vertices = flat.corners.iter().map(|at| {
        let at = frame.min + at.to_vec2() * frame.size();
        Vertex { pos: place(at), uv: cover.at(at), color: cover.color }
    });
    painter.add(Mesh {
        vertices: vertices.collect(),
        indices: flat.triangles.clone(),
        texture_id: cover.id,
    });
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
