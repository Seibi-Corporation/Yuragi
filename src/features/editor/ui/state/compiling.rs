//! The compiler on the table: a program, and what comes from it while it is
//! written.

use std::collections::HashMap;

use super::super::super::data::models::{Chip, ChipKind, Diagram, ObjectId};
use super::super::super::data::services::{CompileProblem, Compiled};
use super::{EditorState, NewObject};

/// The orders and the program that a processor had before its language changed.
pub(super) type Programs = HashMap<ObjectId, [Option<String>; 2]>;

/// What is seen of a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CompileStep {
    Words,
    #[default]
    Tree,
    Orders,
}

impl CompileStep {
    pub const ALL: [Self; 3] = [Self::Words, Self::Tree, Self::Orders];
}

#[derive(Debug, Clone, Default)]
pub struct Compiling {
    pub text: String,
    pub step: CompileStep,
    pub is_new: bool,
    /// It begins to be seen, from its beginning.
    pub is_first: bool,
    /// The processor that it is for. Without one, it comes with a new one.
    chip: Option<ObjectId>,
    bits: u8,
    read: Option<String>,
    /// The last one that was right, that stays while something is half written.
    done: Compiled,
    tree: Diagram,
    problem: Option<CompileProblem>,
}

impl Compiling {
    /// Reads it again when it changed.
    pub fn go_on(&mut self) {
        if self.read.as_ref() == Some(&self.text) {
            return;
        }
        self.read = Some(self.text.clone());
        match Compiled::of(&self.text, self.bits) {
            Ok(done) => {
                self.tree = done.picture();
                (self.done, self.problem) = (done, None);
            }
            Err(problem) => self.problem = Some(problem),
        }
    }

    #[must_use]
    pub const fn done(&self) -> &Compiled {
        &self.done
    }

    #[must_use]
    pub const fn tree(&self) -> &Diagram {
        &self.tree
    }

    #[must_use]
    pub const fn problem(&self) -> Option<&CompileProblem> {
        self.problem.as_ref()
    }

    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.problem.is_none() && !self.text.trim().is_empty()
    }
}

impl EditorState {
    #[must_use]
    pub const fn compiling(&self) -> Option<&Compiling> {
        self.compiling.as_ref()
    }

    pub const fn compiling_mut(&mut self) -> Option<&mut Compiling> {
        self.compiling.as_mut()
    }

    /// Opens the compiler, for a processor or for a new one. `example` is what
    /// there is when nothing was written yet.
    pub fn open_compiler(&mut self, chip: Option<ObjectId>, example: &str) {
        let shape = chip.and_then(|id| self.diagram.shape(id));
        let own = shape.and_then(|shape| Some((shape.chip?, shape.code.clone())));
        let text = own.as_ref().filter(|(chip, code)| chip.is_easy && !code.trim().is_empty());
        let text = text.map_or_else(|| example.to_owned(), |(_, code)| code.clone());
        let bits = own.map_or(Chip::new(ChipKind::Cpu).bits, |(chip, _)| chip.bits);
        let mut open =
            Compiling { text, chip, bits, is_new: true, is_first: true, ..Compiling::default() };
        open.go_on();
        self.compiling = Some(open);
    }

    pub fn close_compiler(&mut self) {
        self.compiling = None;
    }

    /// Gives the program to its processor.
    pub fn use_program(&mut self) {
        let Some(open) = self.compiling.take_if(|open| open.is_ready()) else { return };
        let here = open.chip.filter(|id| self.diagram.contains(*id));
        let id = here.or_else(|| {
            self.add_in_view(&NewObject::Chip(Chip::new(ChipKind::Cpu)));
            self.selection.single()
        });
        let Some(id) = id else { return };
        self.change(None, |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.chip = shape.chip.map(|chip| Chip { is_easy: true, ..chip });
                shape.code = open.text;
            }
        });
        self.select([id]);
    }

    /// Puts its tree in the diagram, in loose pieces.
    pub fn use_tree(&mut self) {
        let Some(open) = self.compiling.take_if(|open| open.is_ready()) else { return };
        self.fits_soon |= self.diagram.shapes().is_empty();
        self.add_in_view(&NewObject::Pieces(open.tree));
    }

    /// From one language to the other, and what was written in each of them
    /// comes back. To the orders goes what the compiler makes, unless the
    /// program was not touched. There is no way from the orders to a program.
    pub fn set_easy(&mut self, id: ObjectId, is_easy: bool, example: &str) {
        let own = self.diagram.shape(id);
        let Some((chip, code)) = own.and_then(|one| Some((one.chip?, one.code.clone()))) else {
            return;
        };
        if chip.is_easy == is_easy {
            return;
        }
        let [hard, easy] = self.programs.entry(id).or_default();
        let new = if is_easy {
            *hard = Some(code);
            easy.get_or_insert_with(|| example.to_owned()).clone()
        } else {
            let is_same = easy.as_ref().is_some_and(|easy| *easy == code);
            let kept = hard.take().unwrap_or_default();
            let done = Compiled::of(&code, chip.bits).map(|done| done.assembly());
            *easy = Some(code);
            if is_same && !kept.is_empty() { kept } else { done.unwrap_or(kept) }
        };
        self.change(None, |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                (shape.chip, shape.code) = (Some(Chip { is_easy, ..chip }), new);
            }
        });
    }
}
