use std::fmt::Write as _;

use egui::{Pos2, Rect, Vec2};

use super::super::super::models::{Contour, Fade, Paint, Shape};
use super::super::DrawingMaker;
use super::paints::seen_paint;
use crate::core::sheet::{attribute, color, escaped, number};
use crate::core::theme::YuragiTheme;

/// The code of some figures, as a person would read it.
pub struct SvgWriter;

impl SvgWriter {
    /// It has a line around that can be told.
    #[must_use]
    pub fn can_write(shape: &Shape) -> bool {
        shape.kind.has_points()
            && shape.picture.is_none()
            && DrawingMaker::contours(shape).is_some()
    }

    /// From the bottom to the top. Returns also where its corner is in the
    /// diagram.
    #[must_use]
    pub fn write<'a>(
        shapes: impl IntoIterator<Item = &'a Shape>,
        theme: YuragiTheme,
    ) -> (String, Pos2) {
        let figures: Vec<_> = shapes
            .into_iter()
            .filter(|shape| Self::can_write(shape))
            .filter_map(|shape| {
                Some((shape, DrawingMaker::contours(shape)?, seen_paint(shape, theme)))
            })
            .collect();
        let bounds = figures.iter().map(|(shape, _, paint)| {
            let line = if paint.line.is_some() { paint.width / 2.0 } else { 0.0 };
            shape.frame.expand(line)
        });
        let bounds =
            bounds.reduce(Rect::union).unwrap_or(Rect::from_min_size(Pos2::ZERO, Vec2::ZERO));
        let corner = Pos2::new(bounds.min.x.floor(), bounds.min.y.floor());
        let size = (bounds.max - corner).ceil();
        let (wide, tall) = (number(size.x), number(size.y));
        let mut code = String::new();
        let _ = writeln!(
            code,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{wide}" height="{tall}" viewBox="0 0 {wide} {tall}">"#,
        );
        let fades = figures
            .iter()
            .enumerate()
            .filter_map(|(index, (_, _, paint))| Some((index + 1, paint.fill?, paint.fade?)));
        for (name, from, fade) in fades {
            gradient(&mut code, name, from, fade);
        }
        for (index, (shape, contours, paint)) in figures.iter().enumerate() {
            figure(&mut code, index + 1, shape, &way(contours, corner), paint);
        }
        code.push_str("</svg>\n");
        (code, corner)
    }
}

fn figure(code: &mut String, index: usize, shape: &Shape, way: &str, paint: &Paint) {
    code.push_str("  <path");
    if !shape.name.is_empty() {
        attribute(code, "id", &escaped(&shape.name));
    }
    attribute(code, "d", way);
    match (paint.fill, paint.fade) {
        (Some(_), Some(_)) => attribute(code, "fill", &format!("url(#fade{index})")),
        (Some(fill), None) => color(code, "fill", "fill-opacity", fill),
        (None, _) => attribute(code, "fill", "none"),
    }
    if let Some(line) = paint.line.filter(|_| paint.width > 0.0) {
        color(code, "stroke", "stroke-opacity", line);
        attribute(code, "stroke-width", &number(paint.width));
        attribute(code, "stroke-linejoin", "round");
    }
    attribute(code, "fill-rule", "evenodd");
    code.push_str("/>\n");
}

fn gradient(code: &mut String, index: usize, from: [u8; 4], fade: Fade) {
    let kind = if fade.round.is_some() { "radialGradient" } else { "linearGradient" };
    let _ = write!(code, r#"  <{kind} id="fade{index}""#);
    if let Some(middle) = fade.round {
        let reach = Fade::reach(middle);
        for (name, value) in [("cx", middle[0]), ("cy", middle[1]), ("r", reach)] {
            attribute(code, name, &number(value));
        }
    } else {
        let [start, end] = fade.ends();
        for (name, value) in [("x1", start.x), ("y1", start.y), ("x2", end.x), ("y2", end.y)] {
            attribute(code, name, &number(value));
        }
    }
    code.push_str(">\n");
    for (place, stop) in [("0", from), ("1", fade.to)] {
        code.push_str("    <stop");
        attribute(code, "offset", place);
        color(code, "stop-color", "stop-opacity", stop);
        code.push_str("/>\n");
    }
    let _ = writeln!(code, "  </{kind}>");
}

/// The line of a figure, from one point to the next.
fn way(contours: &[Contour], corner: Pos2) -> String {
    let mut way = String::new();
    let place = |at: Pos2| {
        let at = at - corner;
        [number(at.x), number(at.y)].join(" ")
    };
    for contour in contours {
        let Some(first) = contour.knots.first() else { continue };
        let _ = write!(way, "{}M{}", if way.is_empty() { "" } else { " " }, place(first.place()));
        let count = contour.stretches().count();
        for (index, (from, to)) in contour.stretches().enumerate() {
            let is_bent = from.after != [0.0, 0.0] || to.before != [0.0, 0.0];
            // The last straight one is the one that closes.
            if !is_bent && contour.is_closed && index + 1 == count {
                break;
            }
            if is_bent {
                let (leave, arrive) =
                    (from.place() + from.after.into(), to.place() + to.before.into());
                let _ = write!(way, " C{} {} {}", place(leave), place(arrive), place(to.place()));
            } else {
                let _ = write!(way, " L{}", place(to.place()));
            }
        }
        if contour.is_closed {
            way.push_str(" Z");
        }
    }
    way
}
