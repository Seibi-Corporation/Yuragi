//! To find anything by its name, and what is done with the right button.

use egui::Pos2;

use super::super::super::data::models::{
    ChipKind, CircuitKind, CubeKind, Label, ObjectId, ShapeKind, StoryKind, TechKind,
};
use super::EditorState;
use crate::core::shortcuts::YuragiAction;

/// Something that comes to the canvas. It is only made when it is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adding {
    Shape(ShapeKind),
    /// With these words from the start.
    Filled(ShapeKind, &'static str),
    Chip(ChipKind),
    Circuit(CircuitKind),
    Story(StoryKind),
    Tech(&'static str, TechKind),
    Thing(Label),
    Cube(CubeKind),
    /// One of the person, by its number.
    Widget(usize),
}

/// What an answer of the finder does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finding {
    Act(YuragiAction),
    Add(Adding),
    Page(usize),
    See(ObjectId),
}

/// The finder while it is open.
#[derive(Debug, Clone, Default)]
pub struct Finder {
    pub words: String,
    /// Its field asks for the keyboard.
    pub is_new: bool,
}

/// The last ones are at hand the next time.
const LAST: usize = 5;

/// Where the menu of the right button is, in the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContextMenu {
    pub place: Pos2,
    /// It is about what is selected, or about the whole canvas.
    pub is_of_selection: bool,
}

impl EditorState {
    #[must_use]
    pub const fn finder(&self) -> Option<&Finder> {
        self.finder.as_ref()
    }

    pub const fn finder_mut(&mut self) -> Option<&mut Finder> {
        self.finder.as_mut()
    }

    pub fn open_finder(&mut self) {
        self.context_menu = None;
        self.finder = Some(Finder { is_new: true, ..Finder::default() });
    }

    pub fn close_finder(&mut self) {
        self.finder = None;
    }

    /// What was used before, the last one first.
    #[must_use]
    pub fn last_found(&self) -> &[Finding] {
        &self.last_found
    }

    /// Keeps it at hand. What is drawn now can be gone the next time.
    pub fn remember(&mut self, finding: Finding) {
        if matches!(finding, Finding::See(_) | Finding::Page(_)) {
            return;
        }
        self.last_found.retain(|one| *one != finding);
        self.last_found.insert(0, finding);
        self.last_found.truncate(LAST);
    }

    /// Goes to something that is drawn, and selects it.
    pub fn see(&mut self, id: ObjectId) {
        let Some(frame) = self.diagram.shape(id).map(|shape| shape.frame) else { return };
        self.select([id]);
        self.camera.glide(|camera| camera.reveal(frame));
    }
}
