use egui::{Pos2, Vec2};

use super::super::super::data::models::{Contour, Knot};
use super::super::super::data::services::Snapping;
use super::EditorState;

/// A drawing that is being made: a click puts a point, and a drag bends it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pen {
    knots: Vec<Knot>,
}

impl Pen {
    #[must_use]
    pub fn knots(&self) -> &[Knot] {
        &self.knots
    }

    pub fn put(&mut self, place: Pos2, free: bool) {
        let place = if free {
            place
        } else {
            Pos2::new(Snapping::on_grid(place.x), Snapping::on_grid(place.y))
        };
        self.knots.push(Knot::corner(place));
    }

    /// The handles of the last point go to the pointer, and to its other side.
    pub fn bend(&mut self, place: Pos2) {
        if let Some(knot) = self.knots.last_mut() {
            let handle: Vec2 = place - knot.place();
            *knot = Knot::new(knot.place(), -handle, handle);
        }
    }

    /// Takes the last point out.
    pub fn step_back(&mut self) {
        self.knots.pop();
    }
}

impl EditorState {
    pub fn start_pen(&mut self) {
        self.select([]);
        self.points = None;
        self.pen = Some(Pen::default());
    }

    #[must_use]
    pub const fn pen(&self) -> Option<&Pen> {
        self.pen.as_ref()
    }

    pub const fn pen_mut(&mut self) -> Option<&mut Pen> {
        self.pen.as_mut()
    }

    /// Leaves the pen. What was drawn becomes a shape when it has two points.
    pub fn finish_pen(&mut self, is_closed: bool) {
        let Some(pen) = self.pen.take() else { return };
        if pen.knots.len() > 1 {
            self.add_drawing(&[Contour { knots: pen.knots, is_closed }]);
        }
    }
}
