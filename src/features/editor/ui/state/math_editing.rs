//! A formula on the table, seen while it is written.

use egui::{Rect, Vec2};

use super::super::super::data::models::{
    Animation, Diagram, Drawing, ObjectId, Recipe, ShapeKind, TrickKind,
};
use super::super::super::data::services::{Cue, MathProblem, Typesetter};
use super::{EditorState, NewObject};
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiCanvas, YuragiMotion, YuragiSwatch};

#[derive(Debug, Clone, Default)]
pub struct MathEditing {
    pub text: String,
    pub is_new: bool,
    /// The one of the diagram that it is.
    id: Option<ObjectId>,
    read: Option<String>,
    /// The last one that was right, alone in a diagram.
    drawing: Diagram,
    problem: Option<MathProblem>,
}

impl MathEditing {
    /// Reads it again when it changed.
    pub fn go_on(&mut self) {
        if self.read.as_ref() == Some(&self.text) {
            return;
        }
        self.read = Some(self.text.clone());
        self.problem = None;
        match alone(&self.text) {
            Ok(drawing) => self.drawing = drawing,
            Err(MathProblem::Empty) => self.drawing = Diagram::default(),
            Err(problem) => self.problem = Some(problem),
        }
    }

    #[must_use]
    pub const fn drawing(&self) -> &Diagram {
        &self.drawing
    }

    #[must_use]
    pub const fn problem(&self) -> Option<&MathProblem> {
        self.problem.as_ref()
    }

    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.problem.is_none() && !self.drawing.shapes().is_empty()
    }

    /// It is in the diagram already.
    #[must_use]
    pub const fn is_known(&self) -> bool {
        self.id.is_some()
    }
}

/// A diagram with only a formula, as large as a new one is.
fn alone(text: &str) -> Result<Diagram, MathProblem> {
    let formula = Typesetter::set(text)?;
    let math = formula.math();
    let size = math.map_or(Vec2::ONE, |math| math.size.into());
    let signs = math.map_or(0, |math| math.signs.len());
    let mut diagram = Diagram::default();
    let frame = Rect::from_center_size(egui::Pos2::ZERO, size * YuragiCanvas::MATH_LETTER);
    let id = diagram.add(ShapeKind::Drawing, frame, YuragiSwatch::default());
    if let Some(shape) = diagram.shape_mut(id) {
        shape.drawing = Some(formula);
        let [least, each, most] = YuragiMotion::WRITING;
        let seconds = (signs as f32).mul_add(each, least).min(most);
        let writing = Animation::new(Recipe::Trick(TrickKind::Write), seconds);
        shape.entrance = Some(Animation { curve: YuragiCurve::LINEAR, ..writing });
    }
    Ok(diagram)
}

impl EditorState {
    #[must_use]
    pub const fn math(&self) -> Option<&MathEditing> {
        self.math.as_ref()
    }

    pub const fn math_mut(&mut self) -> Option<&mut MathEditing> {
        self.math.as_mut()
    }

    /// Opens the selected formula, or a new one.
    pub fn open_math(&mut self) {
        let shape = self.single_shape();
        let known = shape.and_then(|shape| Some((shape.id, shape.math()?)));
        let known = known.filter(|(id, _)| !self.diagram.is_locked(*id));
        let mut open = MathEditing { is_new: true, ..MathEditing::default() };
        if let Some((id, math)) = known {
            (open.id, open.text) = (Some(id), math.text.clone());
        }
        open.go_on();
        self.math = Some(open);
    }

    pub fn close_math(&mut self) {
        self.math = None;
    }

    /// Puts the formula in the diagram, or changes the one that it was.
    pub fn use_math(&mut self) {
        let Some(open) = self.math.take_if(|open| open.is_ready()) else { return };
        match open.id.filter(|id| self.diagram.contains(*id)) {
            Some(id) => self.rewrite(id, &open.drawing),
            None => self.add_math(open.drawing),
        }
    }

    /// Adds a formula that was copied from another place. Says if it is one.
    pub fn bring_math(&mut self, text: &str) -> bool {
        let formula = Typesetter::inside(text).and_then(|inside| alone(inside).ok());
        formula.map(|formula| self.add_math(formula)).is_some()
    }

    fn add_math(&mut self, formula: Diagram) {
        self.add_in_view(&NewObject::Pieces(formula));
        self.write_math();
    }

    /// The same formula with another text: its letters stay as large, and it
    /// turns into the new one.
    fn rewrite(&mut self, id: ObjectId, formula: &Diagram) {
        let Some(new) = formula.shapes().first().and_then(|shape| shape.drawing.clone()) else {
            return;
        };
        let was = self.diagram.shape(id).cloned();
        self.change(None, |diagram| {
            let Some(shape) = diagram.shape_mut(id) else { return };
            let size = |drawing: Option<&Drawing>| {
                drawing.and_then(|one| one.math()).map(|math| Vec2::from(math.size))
            };
            let paint = shape.drawing.as_ref().and_then(|one| one.paint());
            if let (Some(was), Some(now)) = (size(shape.drawing.as_ref()), size(Some(&new))) {
                let letter = shape.frame.height() / was.y;
                shape.frame = Rect::from_center_size(shape.frame.center(), now * letter);
            }
            shape.drawing = Some(if paint.is_some() { new.painted(paint) } else { new });
        });
        self.select([id]);
        self.centered = Some((id, None));
        if let Some(was) = was {
            let (seconds, curve) = (YuragiMotion::FORMULA_TURNS, YuragiCurve::EASE_IN_OUT);
            self.stage.follow(Cue::Morph { was: Box::new(was), seconds, curve }, &self.diagram);
        }
    }

    /// A panel that opens, or a longer formula, would take it to a side.
    pub(super) fn keep_centered(&mut self, view: Rect) {
        let Some((id, seen)) = self.centered else { return };
        if seen != Some(view)
            && let Some(frame) = self.diagram.shape(id).map(|shape| shape.frame)
        {
            self.camera.glide(|camera| camera.center_on(frame));
            self.centered = Some((id, Some(view)));
        } else if !self.stage.is_acting() {
            self.centered = None;
        }
    }

    /// The selected formula is written again, to see it.
    pub fn write_math(&mut self) {
        let shape = self.single_shape();
        if let Some((id, writing)) = shape.and_then(|shape| Some((shape.id, shape.entrance?))) {
            self.preview(id, writing);
            self.centered = Some((id, None));
        }
    }
}
