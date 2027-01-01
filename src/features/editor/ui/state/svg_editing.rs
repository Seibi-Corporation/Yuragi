//! The code of some figures on the table, and what comes from it.

use egui::{Pos2, Rect};

use super::super::super::data::models::{Diagram, ObjectId, Paint, Shape};
use super::super::super::data::services::{SvgProblem, SvgReader, SvgWriter, seen_paint};
use super::{EditorState, NewObject};
use crate::core::theme::YuragiTheme;

#[derive(Debug, Clone, Default)]
pub struct SvgEditing {
    pub text: String,
    pub is_new: bool,
    /// The figures that it is the code of, from the bottom to the top, with the
    /// colors that were written.
    figures: Vec<(ObjectId, Paint)>,
    /// Where its corner is in the diagram.
    corner: Pos2,
    read: Option<String>,
    drawing: Diagram,
    problem: Option<SvgProblem>,
}

impl SvgEditing {
    /// Reads it again when it changed.
    pub fn go_on(&mut self) {
        if self.read.as_ref() == Some(&self.text) {
            return;
        }
        self.read = Some(self.text.clone());
        if self.text.trim().is_empty() {
            (self.drawing, self.problem) = (Diagram::default(), None);
            return;
        }
        match SvgReader::parts(&self.text) {
            Ok((parts, _)) => {
                self.drawing = Diagram::default();
                for part in &parts {
                    self.drawing.copy_of(part);
                }
                self.problem = None;
            }
            Err(problem) => self.problem = Some(problem),
        }
    }

    /// The last one that was right.
    #[must_use]
    pub const fn drawing(&self) -> &Diagram {
        &self.drawing
    }

    #[must_use]
    pub const fn problem(&self) -> Option<SvgProblem> {
        self.problem
    }

    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.problem.is_none() && !self.drawing.shapes().is_empty()
    }

    /// It is the code of something that is in the diagram.
    #[must_use]
    pub const fn has_figures(&self) -> bool {
        !self.figures.is_empty()
    }
}

impl EditorState {
    #[must_use]
    pub const fn svg(&self) -> Option<&SvgEditing> {
        self.svg.as_ref()
    }

    pub const fn svg_mut(&mut self) -> Option<&mut SvgEditing> {
        self.svg.as_mut()
    }

    /// Opens the code of the selected figures, or a new one with `example`.
    pub fn open_svg(&mut self, theme: YuragiTheme, example: &str) {
        let mut open = SvgEditing { is_new: true, ..SvgEditing::default() };
        if self.can_paint() {
            let shapes = self.diagram.shapes().iter().map(AsRef::as_ref);
            let figures: Vec<&Shape> =
                shapes.filter(|shape| self.selection.contains(shape.id)).collect();
            (open.text, open.corner) = SvgWriter::write(figures.iter().copied(), theme);
            let paints = figures.iter().map(|shape| (shape.id, seen_paint(shape, theme)));
            open.figures = paints.collect();
        } else {
            example.clone_into(&mut open.text);
        }
        open.go_on();
        self.svg = Some(open);
    }

    pub fn close_svg(&mut self) {
        self.svg = None;
    }

    /// Changes the figures for what the code says now. Each one is still the
    /// same object, with its words, its lines and what it does.
    pub fn use_svg(&mut self) {
        let Some(open) = self.svg.take_if(|open| open.is_ready()) else { return };
        let was: Vec<_> =
            open.figures.iter().filter(|(id, _)| self.diagram.contains(*id)).copied().collect();
        if was.is_empty() {
            self.fits_soon |= self.diagram.shapes().is_empty();
            // A small icon grows, as a file that is brought.
            let Ok(pieces) = SvgReader::read(&open.text) else { return };
            self.add_in_view(&NewObject::Pieces(pieces));
            return;
        }
        let parts = open.drawing.shapes();
        let by = open.corner.to_vec2();
        let ids = self.change(None, |diagram| {
            let mut ids = Vec::new();
            for (index, part) in parts.iter().enumerate() {
                let frame = part.frame.translate(by);
                let Some((id, paint)) = was.get(index) else {
                    ids.push(diagram.copy_of(&Shape { frame, ..Shape::clone(part) }));
                    continue;
                };
                if let Some(shape) = diagram.shape_mut(*id) {
                    become_part(shape, part, frame, *paint);
                }
                ids.push(*id);
            }
            let gone: Vec<_> = was.iter().skip(parts.len()).map(|(id, _)| *id).collect();
            diagram.remove(&gone);
            if parts.len() > was.len() {
                diagram.bring_to_front(&ids);
            }
            ids
        });
        self.select(ids);
    }
}

/// Something that did not change in the code does not change here: a figure is
/// still a figure, and its colors are still the ones of the palette.
fn become_part(shape: &mut Shape, part: &Shape, frame: Rect, written: Paint) {
    let paint = |one: &Shape| one.drawing.as_ref().and_then(|drawing| drawing.paint());
    let now = paint(part);
    let is_same_paint = now.is_some_and(|now| is_like(now, written));
    let is_same_line = SvgWriter::write([&*shape], YuragiTheme::Light).0
        == SvgWriter::write([&painted(part, frame, shape)], YuragiTheme::Light).0;
    shape.name.clone_from(&part.name);
    if is_same_paint && is_same_line {
        return;
    }
    let kept = if is_same_paint { paint(shape) } else { now };
    shape.kind = part.kind;
    shape.picture.clone_from(&part.picture);
    shape.drawing = part.drawing.as_ref().map(|drawing| drawing.painted(kept));
    shape.frame = frame;
}

/// A part with the colors and the name that the figure has, to compare lines.
fn painted(part: &Shape, frame: Rect, shape: &Shape) -> Shape {
    let paint = Some(seen_paint(shape, YuragiTheme::Light));
    let drawing = part.drawing.as_ref().map(|drawing| drawing.painted(paint));
    Shape { drawing, frame, name: shape.name.clone(), ..part.clone() }
}

/// The code has two decimals.
fn is_like(one: Paint, two: Paint) -> bool {
    let near = |one: f32, two: f32| (one - two).abs() < 0.5;
    let fades = match (one.fade, two.fade) {
        (None, None) => true,
        (Some(one), Some(two)) => one.to == two.to && near(one.degrees, two.degrees),
        _ => false,
    };
    let is_wide = one.line.is_none() || near(one.width, two.width);
    one.fill == two.fill && one.line == two.line && is_wide && fades
}
