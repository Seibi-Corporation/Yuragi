//! The blocks with energy while they are drawn: they stay in their cells, and a
//! brush puts many of them.

use egui::{Pos2, Rect, Vec2};

use super::super::super::data::models::{Cube, Diagram, ObjectId, Shape, ShapeKind};
use super::super::super::data::services::{cell_at, corner_of};
use super::{Change, EditorState};
use crate::core::theme::YuragiSwatch;

/// What goes on the sheet where the person draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CubeBrush {
    Put(Cube),
    Erase,
}

impl EditorState {
    #[must_use]
    pub const fn cube_brush(&self) -> Option<CubeBrush> {
        self.cube_brush
    }

    /// Takes a brush, or leaves the one that it had.
    pub fn take_brush(&mut self, brush: CubeBrush) {
        let kind = |brush| match brush {
            CubeBrush::Put(cube) => Some(cube.kind),
            CubeBrush::Erase => None,
        };
        let is_same = self.cube_brush.is_some_and(|now| kind(now) == kind(brush));
        self.cube_brush = (!is_same).then_some(brush);
        self.select([]);
    }

    pub const fn leave_brush(&mut self) {
        self.cube_brush = None;
    }

    /// Turns the brush, or the cubes that are selected. Says if there was
    /// something to turn.
    pub fn turn_cubes(&mut self) -> bool {
        if let Some(CubeBrush::Put(cube)) = &mut self.cube_brush {
            *cube = cube.turned();
            return true;
        }
        let ids: Vec<_> = self
            .selected_shapes()
            .filter(|shape| shape.cube.is_some_and(|cube| cube.kind.has_way()))
            .map(|shape| shape.id)
            .collect();
        if ids.is_empty() {
            return false;
        }
        self.change(None, |diagram| {
            for id in ids {
                if let Some(cube) = diagram.shape_mut(id).and_then(|shape| shape.cube.as_mut()) {
                    *cube = cube.turned();
                }
            }
        });
        true
    }

    pub fn set_cube(&mut self, id: ObjectId, cube: Cube) {
        self.change(Some(Change::Chip(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.cube = Some(cube);
            }
        });
    }

    /// Adds one in the cell of a point, in the place of the one that was there.
    pub fn add_cube(&mut self, cube: Cube, center: Pos2) -> ObjectId {
        let cell = cell_at(center - Cube::size() / 2.0);
        let was = self.cube_in(cell);
        let id = self.change(None, |diagram| put(diagram, cube, cell, was));
        self.select([id]);
        id
    }

    pub(super) fn cube_in(&self, cell: [i32; 2]) -> Option<ObjectId> {
        let mut shapes = self.diagram.shapes().iter();
        shapes
            .find(|shape| shape.cube.is_some() && cell_at(shape.frame.min) == cell)
            .map(|shape| shape.id)
    }

    /// Uses the brush in a point. All that is done until `end_stroke` is one
    /// step.
    pub fn stroke(&mut self, place: Pos2) {
        let Some(brush) = self.cube_brush else { return };
        let cell = cell_at(place - Cube::size() / 2.0);
        let was = self.cube_in(cell);
        match brush {
            CubeBrush::Put(cube) => {
                let is_there = was
                    .and_then(|id| self.diagram.shape(id))
                    .is_some_and(|shape| shape.cube == Some(cube));
                if !is_there {
                    self.change(Some(Change::Brush), |diagram| put(diagram, cube, cell, was));
                }
            }
            CubeBrush::Erase => {
                if let Some(id) = was {
                    self.change(Some(Change::Brush), |diagram| diagram.remove(&[id]));
                }
            }
        }
    }

    pub fn end_stroke(&mut self) {
        self.history.close_step();
    }

    /// A step of the arrow keys: cubes go from cell to cell.
    pub(super) fn step_of(&self, by: Vec2) -> Vec2 {
        let is_cube = |shape: &Shape| shape.cube.is_some();
        if self.selected_shapes().any(is_cube) {
            let one = |part: f32| if part == 0.0 { 0.0 } else { part.signum() };
            return Vec2::new(one(by.x), one(by.y)) * Cube::size();
        }
        by
    }

    /// How far a selection of cubes goes to fit in the cells. Nothing when
    /// there is something else in it.
    pub(super) fn by_cells(&self, frames: &[(ObjectId, Rect)], by: Vec2) -> Option<Vec2> {
        let is_cube = |id| self.diagram.shape(id).is_some_and(|shape| shape.cube.is_some());
        let (_, first) = frames.first()?;
        let all = frames.iter().all(|(id, _)| is_cube(*id));
        all.then(|| corner_of(cell_at(first.min + by)) - first.min)
    }
}

fn put(diagram: &mut Diagram, cube: Cube, cell: [i32; 2], was: Option<ObjectId>) -> ObjectId {
    let frame = Rect::from_min_size(corner_of(cell), Cube::size());
    let id = was.unwrap_or_else(|| diagram.add(ShapeKind::Cube, frame, YuragiSwatch::default()));
    if let Some(shape) = diagram.shape_mut(id) {
        shape.cube = Some(cube);
        shape.level = if cube.is_lit() { Shape::FULL } else { 0.0 };
    }
    id
}
