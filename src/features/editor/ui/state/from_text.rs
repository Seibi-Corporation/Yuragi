//! A diagram that comes from a text, seen while it is written.

use egui::{Rect, pos2};

use super::super::super::data::models::{Diagram, ObjectId};
use super::super::super::data::services::{Snapping, TextKind, TextProblem, TextProblemKind};
use super::EditorState;

/// The text on the table. Nothing changes until it is used.
#[derive(Debug, Clone, Default)]
pub struct FromText {
    pub text: String,
    /// What the person says that it is.
    pub kind: Option<TextKind>,
    /// It was pasted, so it could also be only words.
    pub is_pasted: bool,
    pub is_new: bool,
    read: Option<(String, Option<TextKind>)>,
    /// The last one that was right, that stays in view while something is
    /// half written.
    drawing: Diagram,
    problem: Option<TextProblem>,
}

impl FromText {
    /// What it is: what the person says, or what it looks like.
    #[must_use]
    pub fn found(&self) -> Option<TextKind> {
        self.kind.or_else(|| TextKind::of(&self.text))
    }

    /// Reads it again when it changed.
    pub fn go_on(&mut self) {
        let is_read =
            self.read.as_ref().is_some_and(|(text, kind)| *text == self.text && *kind == self.kind);
        if is_read {
            return;
        }
        self.read = Some((self.text.clone(), self.kind));
        self.problem = None;
        if self.text.trim().is_empty() {
            self.drawing = Diagram::default();
            return;
        }
        match self.found().map(|kind| kind.read(&self.text)) {
            Some(Ok(drawing)) => self.drawing = drawing,
            Some(Err(problem)) => self.problem = Some(problem),
            None => {
                let kind = TextProblemKind::Unknown(String::new());
                self.problem = Some(TextProblem { line: 0, kind });
            }
        }
    }

    #[must_use]
    pub const fn drawing(&self) -> &Diagram {
        &self.drawing
    }

    #[must_use]
    pub const fn problem(&self) -> Option<&TextProblem> {
        self.problem.as_ref()
    }

    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.problem.is_none() && !self.drawing.shapes().is_empty()
    }
}

/// The last text that was used, and what came from it.
#[derive(Debug, Clone, Default)]
pub(super) struct LastText {
    text: String,
    kind: Option<TextKind>,
    ids: Vec<ObjectId>,
}

impl EditorState {
    #[must_use]
    pub const fn from_text(&self) -> Option<&FromText> {
        self.from_text.as_ref()
    }

    pub const fn from_text_mut(&mut self) -> Option<&mut FromText> {
        self.from_text.as_mut()
    }

    /// Opens the window: with what was pasted, or with the last text while
    /// what came from it is still there.
    pub fn open_text(&mut self, pasted: Option<String>) {
        let mut open = FromText { is_new: true, ..FromText::default() };
        if let Some(text) = pasted {
            (open.text, open.is_pasted) = (text, true);
        } else if self.can_renew() {
            open.text.clone_from(&self.last_text.text);
            open.kind = self.last_text.kind;
        }
        open.go_on();
        self.from_text = Some(open);
    }

    pub fn close_text(&mut self) {
        self.from_text = None;
    }

    /// What came from the last text is still in the diagram.
    #[must_use]
    pub fn can_renew(&self) -> bool {
        self.last_text.ids.iter().any(|id| self.diagram.contains(*id))
    }

    /// Puts the drawing in the diagram, or in the place of the last one.
    pub fn use_text(&mut self, renews: bool) {
        let Some(open) = self.from_text.take_if(|open| open.is_ready()) else { return };
        let drawing = open.drawing;
        let ids = if renews && self.can_renew() {
            let old = std::mem::take(&mut self.last_text.ids);
            self.change(None, |diagram| diagram.renew(&old, &drawing))
        } else {
            let Some(bounds) = drawing.bounds() else { return };
            self.fits_soon |= self.diagram.shapes().is_empty();
            let place = Rect::from_center_size(self.camera.center(), bounds.size());
            let place = self.free_place(place, None);
            let corner = pos2(Snapping::on_grid(place.min.x), Snapping::on_grid(place.min.y));
            self.change(None, |diagram| diagram.insert(&drawing, corner - bounds.min))
        };
        self.last_text = LastText { text: open.text, kind: open.kind, ids: ids.clone() };
        self.select(ids);
        self.see_selection();
    }

    /// Goes to the selection when a part of it is out of view.
    fn see_selection(&mut self) {
        let bounds = self.selected_shapes().map(|shape| shape.frame).reduce(Rect::union);
        let Some(bounds) = bounds else { return };
        let camera = &self.camera;
        let view = camera.view();
        if !self.fits_soon && !view.contains_rect(camera.rect_to_screen(bounds)) {
            self.camera.glide(|camera| camera.fit(bounds));
        }
    }

    /// Puts in order the selection, or everything.
    pub fn arrange(&mut self) {
        let chosen: Vec<_> = self.selected_shapes().map(|shape| shape.id).collect();
        let is_all = chosen.len() < 2;
        let all = || self.diagram.shapes().iter().map(|shape| shape.id).collect();
        let ids = if is_all { all() } else { chosen };
        let moves = self.arrange_way.moves(&self.diagram, &ids);
        self.change(None, |diagram| {
            for (id, by) in moves {
                if let Some(shape) = diagram.shape_mut(id) {
                    shape.translate(by);
                }
            }
        });
        if is_all {
            self.fit_all();
        } else {
            self.see_selection();
        }
    }

    /// There are two shapes or more to put in order.
    #[must_use]
    pub fn can_arrange(&self) -> bool {
        self.diagram.shapes().len() > 1
    }
}
