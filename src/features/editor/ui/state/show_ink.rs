//! What who presents draws over the diagram, and what they point at. It is never
//! a part of the diagram.

use egui::{Pos2, Vec2};

/// What the pointer does while it is presented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShowTool {
    /// It goes on with each click.
    #[default]
    Hand,
    /// A light that everybody sees, and that leaves a trail.
    Light,
    Pencil,
}

#[derive(Debug, Clone, Default)]
pub struct ShowInk {
    pub tool: ShowTool,
    /// In the places of the diagram, so they stay with it when the camera goes.
    lines: Vec<Vec<Pos2>>,
    is_drawing: bool,
    /// Where the light was, and when.
    pub trail: Vec<(Pos2, f64)>,
    /// The window with the notes is open.
    pub has_notes: bool,
    /// When it began to be presented.
    pub since: Option<f64>,
}

/// More points than anybody draws in a presentation.
const MOST_LINES: usize = 2000;

impl ShowInk {
    #[must_use]
    pub fn lines(&self) -> &[Vec<Pos2>] {
        &self.lines
    }

    /// The pencil is here now. `near` is the least that it has to move.
    pub fn draw(&mut self, place: Pos2, near: f32) {
        if !self.is_drawing {
            if self.lines.len() >= MOST_LINES {
                return;
            }
            self.is_drawing = true;
            // Only a touch is a point too.
            self.lines.push(vec![place, place + Vec2::splat(f32::EPSILON)]);
            return;
        }
        if let Some(line) = self.lines.last_mut()
            && line.last().is_none_or(|last| last.distance(place) >= near)
        {
            line.push(place);
        }
    }

    pub const fn lift(&mut self) {
        self.is_drawing = false;
    }

    /// The last line, or all of them.
    pub fn erase(&mut self, all: bool) {
        self.lift();
        if all { self.lines.clear() } else { _ = self.lines.pop() }
    }

    pub fn take(&mut self, tool: ShowTool) {
        self.lift();
        self.trail.clear();
        self.tool = if self.tool == tool { ShowTool::Hand } else { tool };
    }
}
