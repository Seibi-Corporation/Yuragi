//! Several things in line, and the look of one for the others.

use egui::{Rect, Vec2};

use super::super::super::data::models::{
    ConnectorLook, Diagram, ObjectId, Paint, Shape, ShapeKind, Texture,
};
use super::super::super::data::services::{Aligning, DrawingMaker, SvgWriter};
use super::EditorState;
use crate::core::theme::YuragiSwatch;

/// How something looks, without what it says nor where it is.
#[derive(Debug, Clone, PartialEq)]
pub enum CopiedLook {
    Shape { swatch: YuragiSwatch, paint: Option<Paint>, texture: Option<Texture> },
    Connector(ConnectorLook),
}

impl EditorState {
    /// The things that move: each group is one, unless all of them are only one
    /// group.
    fn units(&self) -> Vec<(Vec<ObjectId>, Rect)> {
        let mut units: Vec<(Option<u32>, Vec<ObjectId>, Rect)> = Vec::new();
        let free = || self.selected_shapes().filter(|shape| !self.diagram.is_locked(shape.id));
        let first = free().next().and_then(|shape| shape.group);
        let is_one = first.is_some() && free().all(|shape| shape.group == first);
        for shape in free() {
            let group = shape.group.filter(|_| !is_one);
            let known = units.iter_mut().find(|(one, ..)| group.is_some() && *one == group);
            if let Some((_, ids, frame)) = known {
                ids.push(shape.id);
                *frame = frame.union(shape.frame);
            } else {
                units.push((group, vec![shape.id], shape.frame));
            }
        }
        units.into_iter().map(|(_, ids, frame)| (ids, frame)).collect()
    }

    /// How many things would move.
    #[must_use]
    pub fn unit_count(&self) -> usize {
        self.units().len()
    }

    pub fn align(&mut self, aligning: Aligning) {
        let units = self.units();
        let frames: Vec<_> = units.iter().map(|(_, frame)| *frame).collect();
        let moves = aligning.moves(&frames);
        self.change(None, |diagram| {
            for ((ids, _), by) in units.iter().zip(moves).filter(|(_, by)| *by != Vec2::ZERO) {
                for id in ids {
                    if let Some(shape) = diagram.shape_mut(*id) {
                        shape.translate(by);
                    }
                }
            }
        });
    }

    /// As wide and as tall as the first one that was selected.
    pub fn same_size(&mut self) {
        let free = self.selected_shapes().filter(|shape| shape.cube.is_none());
        let shapes: Vec<_> = free.map(|shape| (shape.id, shape.frame)).collect();
        let Some((_, first)) = shapes.first().copied() else { return };
        self.change(None, |diagram| {
            for (id, frame) in shapes {
                if let Some(shape) = diagram.shape_mut(id) {
                    shape.frame = Rect::from_center_size(frame.center(), first.size());
                }
            }
        });
    }

    #[must_use]
    pub const fn copied_look(&self) -> Option<&CopiedLook> {
        self.copied_look.as_ref()
    }

    /// Keeps how the first selected thing looks.
    pub fn copy_look(&mut self) {
        let shape = self.selected_shapes().next().map(|shape| CopiedLook::Shape {
            swatch: shape.swatch,
            paint: shape.drawing.as_ref().and_then(|drawing| drawing.paint()),
            texture: shape.texture,
        });
        let connector = || Some(CopiedLook::Connector(self.single_connector()?.look.clone()));
        if let Some(look) = shape.or_else(connector) {
            self.copied_look = Some(look);
        }
    }
    /// A look was copied, and there is where to put it.
    #[must_use]
    pub const fn can_paste_look(&self) -> bool {
        self.copied_look.is_some() && !self.selection.is_empty()
    }

    /// Gives that look to everything that is selected and can have it.
    pub fn paste_look(&mut self) {
        let Some(look) = self.copied_look.clone() else { return };
        let ids = self.selection.ids().to_vec();
        self.change(None, |diagram| {
            for id in ids {
                match &look {
                    CopiedLook::Shape { swatch, paint, texture } => {
                        if let Some(shape) = diagram.shape_mut(id) {
                            (shape.swatch, shape.texture) = (*swatch, *texture);
                            dress(shape, *paint);
                        }
                    }
                    CopiedLook::Connector(look) => relook(diagram, id, look),
                }
            }
        });
    }
}

/// Its words are still its own, and the states where it is not seen.
fn relook(diagram: &mut Diagram, id: ObjectId, look: &ConnectorLook) {
    if let Some(one) = diagram.connector_mut(id) {
        one.look = ConnectorLook {
            words: one.look.words.clone(),
            start_words: one.look.start_words.clone(),
            end_words: one.look.end_words.clone(),
            away: one.look.away.clone(),
            ..look.clone()
        };
    }
}

/// Colors that are not of the palette need a figure made of points.
fn dress(shape: &mut Shape, paint: Option<Paint>) {
    if let Some(drawing) = &shape.drawing {
        shape.drawing = Some(drawing.painted(paint));
        return;
    }
    if paint.is_none() || !SvgWriter::can_write(shape) {
        return;
    }
    let contours = DrawingMaker::contours(shape).unwrap_or_default();
    if let Some((drawing, _)) = DrawingMaker::fit(&contours, paint) {
        shape.kind = ShapeKind::Drawing;
        shape.drawing = Some(drawing);
    }
}
