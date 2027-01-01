use egui::{Pos2, Rect, vec2};
use kurbo::{Affine, BezPath, Shape as _, Stroke, StrokeOpts};
use ratex_layout::{LayoutOptions, layout_with_fallback_metrics, to_display_list, validate_layout};
use ratex_parser::{ParseError, parse};
use ratex_types::color::Color;
use ratex_types::display_item::DisplayItem;
use ratex_types::path_command::PathCommand;

use super::super::super::models::{Contour, Drawing, Math, Sign};
use super::super::DrawingMaker;
use super::letters::{letter, others};
use crate::core::theme::YuragiCanvas;

/// Why a formula cannot be drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MathProblem {
    /// There is nothing to draw.
    Empty,
    TooMuch,
    /// A command that does not exist, as it was written.
    Unknown(String),
    /// Something was opened, and not closed.
    Open,
    /// What is near of what is not understood.
    Near(String),
    Wrong,
}

/// Puts the letters of a formula in their places.
pub struct Typesetter;

/// The signs are made larger than they are, or near points would be one.
const LARGE: f64 = 100.0;
/// How a sign that is only a line is called.
const LINE: u32 = 0;
/// The line of what is not filled.
const THIN: f64 = 0.04;
const DASH: f64 = 0.15;
const NEAR: usize = 12;

impl Typesetter {
    /// The drawing of a text in LaTeX, with each of its signs.
    ///
    /// # Errors
    /// When the text is not a formula.
    pub fn set(text: &str) -> Result<Drawing, MathProblem> {
        let text = Self::inside(text).unwrap_or_else(|| text.trim());
        if text.is_empty() {
            return Err(MathProblem::Empty);
        }
        if text.len() > Math::MOST_TEXT {
            return Err(MathProblem::TooMuch);
        }
        let nodes = parse(text).map_err(|error| problem(&error, text))?;
        let tree = layout_with_fallback_metrics(&nodes, &LayoutOptions::default(), others(text));
        validate_layout(&tree).map_err(|_| MathProblem::TooMuch)?;
        let list = to_display_list(&tree);
        if list.items.len() > Math::MOST_SIGNS {
            return Err(MathProblem::TooMuch);
        }
        let mut whole = kurbo::Rect::new(0.0, 0.0, list.width, list.total_height());
        let (mut signs, mut contours) = (Vec::new(), Vec::new());
        for item in &list.items {
            let (code, color, path) = sign(item);
            let bounds = path.bounding_box();
            let parts = DrawingMaker::from_path(&(Affine::scale(LARGE) * path));
            // What is filled closes by itself.
            let parts = parts.into_iter().filter(|one| one.knots.len() > 2);
            let parts: Vec<_> = parts.map(|one| Contour { is_closed: true, ..one }).collect();
            if parts.is_empty() {
                continue;
            }
            whole = whole.union(bounds);
            signs.push(Sign { code, contours: parts.len(), color: own_color(color) });
            contours.extend(parts);
        }
        if signs.is_empty() {
            return Err(MathProblem::Empty);
        }
        let side = |number: f64| (number * LARGE) as f32;
        let corner = Pos2::new(side(whole.x0), side(whole.y0));
        let size = vec2(side(whole.width()), side(whole.height())).max(vec2(1.0, 1.0));
        let drawn = Drawing::fitted(&contours, Rect::from_min_size(corner, size), None);
        let size = (size / LARGE as f32).into();
        let contours = drawn.contours().iter().map(short).collect();
        let drawing = Drawing::written(contours, Math { text: text.to_owned(), size, signs });
        drawing.is_right().then_some(drawing).ok_or(MathProblem::TooMuch)
    }

    /// What is between the signs that say that it is a formula, in a text that
    /// was copied from another place.
    #[must_use]
    pub fn inside(text: &str) -> Option<&str> {
        let text = text.trim();
        let ends = [("$$", "$$"), ("\\[", "\\]"), ("\\(", "\\)"), ("$", "$")];
        let inside = |(start, end)| text.strip_prefix(start)?.strip_suffix(end);
        let inside = ends.into_iter().find_map(inside).map(str::trim);
        let is_environment = text.starts_with("\\begin{") && text.ends_with('}');
        // Two prices in a line are not a formula.
        let inside = inside.filter(|inside| !inside.is_empty() && !inside.contains('$'));
        inside.or_else(|| is_environment.then_some(text))
    }
}

/// Which sign it is, its color, and its outline where it goes.
fn sign(item: &DisplayItem) -> (u32, Color, BezPath) {
    let at = |x: f64, y: f64| Affine::translate((x, y));
    match item {
        DisplayItem::GlyphPath { x, y, scale, font, char_code, color } => {
            let path = letter(font, *char_code).unwrap_or_default();
            (*char_code, *color, at(*x, *y) * Affine::scale(*scale) * path)
        }
        DisplayItem::Line { x, y, width, thickness, color, dashed } => {
            let high = thickness / 2.0;
            let line = |from: f64, to: f64| kurbo::Rect::new(from, y - high, to, y + high);
            let step = if *dashed { DASH.max(width / DASH.recip().powi(3)) } else { *width };
            let mut path = BezPath::new();
            let mut from = *x;
            while from < x + width {
                path.extend(line(from, (from + step).min(x + width)).to_path(1.0));
                from += 2.0 * step.max(f64::EPSILON);
            }
            (LINE, *color, path)
        }
        DisplayItem::Rect { x, y, width, height, color } => {
            (LINE, *color, kurbo::Rect::new(*x, *y, x + width, y + height).to_path(1.0))
        }
        DisplayItem::Path { x, y, commands, fill, color } => {
            let path = at(*x, *y) * way(commands);
            let line = || {
                let (line, options) = (Stroke::new(THIN), StrokeOpts::default());
                kurbo::stroke(path.clone(), &line, &options, YuragiCanvas::MATH_FLAT)
            };
            let path = if *fill { path } else { line() };
            (LINE, *color, path)
        }
    }
}

fn way(commands: &[PathCommand]) -> BezPath {
    let mut path = BezPath::new();
    for command in commands {
        // A file of curves always starts by going somewhere.
        let is_start = matches!(command, PathCommand::MoveTo { .. });
        if path.elements().is_empty() && !is_start {
            continue;
        }
        match *command {
            PathCommand::MoveTo { x, y } => path.move_to((x, y)),
            PathCommand::LineTo { x, y } => path.line_to((x, y)),
            PathCommand::QuadTo { x1, y1, x, y } => path.quad_to((x1, y1), (x, y)),
            PathCommand::CubicTo { x1, y1, x2, y2, x, y } => {
                path.curve_to((x1, y1), (x2, y2), (x, y));
            }
            PathCommand::Close => path.close_path(),
        }
    }
    path
}

/// The black of a formula is the color of its figure.
fn own_color(color: Color) -> Option<[u8; 4]> {
    let part = |part: f32| (part.clamp(0.0, 1.0) * f32::from(u8::MAX)).round() as u8;
    (color != Color::BLACK).then(|| [color.r, color.g, color.b, color.a].map(part))
}

/// With no more decimals than what is seen: a file is smaller.
fn short(contour: &Contour) -> Contour {
    const PARTS: f32 = 1e5;
    let round = |place: [f32; 2]| place.map(|side| (side * PARTS).round() / PARTS);
    let mut contour = contour.clone();
    for knot in &mut contour.knots {
        (knot.at, knot.before, knot.after) =
            (round(knot.at), round(knot.before), round(knot.after));
    }
    contour
}

fn problem(error: &ParseError, text: &str) -> MathProblem {
    const UNKNOWN: [&str; 2] = ["Undefined control sequence: ", "No such environment: "];
    let message = error.message.as_str();
    if let Some(name) = UNKNOWN.iter().find_map(|start| message.strip_prefix(start)) {
        return MathProblem::Unknown(name.trim().to_owned());
    }
    let is_over = error.loc.as_ref().is_some_and(|loc| loc.start >= text.len());
    if is_over || message.contains("EOF") {
        return MathProblem::Open;
    }
    let near = error.loc.as_ref().and_then(|loc| text.get(loc.start..));
    let near: String = near.unwrap_or_default().chars().take(NEAR).collect();
    let near = near.trim();
    if near.is_empty() { MathProblem::Wrong } else { MathProblem::Near(near.to_owned()) }
}
