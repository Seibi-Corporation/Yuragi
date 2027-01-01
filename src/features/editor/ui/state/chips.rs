//! The parts that work with signals: adding them, setting them and joining
//! them without having to aim at a pin.

use egui::{Pos2, Rect, vec2};

use super::super::super::data::models::{Chip, ChipKind, End, Flow, ObjectId, ShapeKind};
use super::super::super::data::services::Snapping;
use super::{Change, EditorState};
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

/// What the panel of the left offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PanelGroup {
    #[default]
    Shapes,
    Uml,
    Logic,
    Sums,
    Memory,
    Devices,
    /// From a gate to a computer.
    Computer,
    Cubes,
    Stories,
    Techs,
}

/// It counts, so something is seen from the start.
const FIRST_PROGRAM: &str = include_str!("count.asm");

impl EditorState {
    pub fn add_chip(&mut self, chip: Chip, center: Pos2) -> ObjectId {
        let corner = center - chip.size() / 2.0;
        let corner = Pos2::new(Snapping::on_grid(corner.x), Snapping::on_grid(corner.y));
        let frame = self.free_place(Rect::from_min_size(corner, chip.size()), None);
        let id = self.change(None, |diagram| {
            let id = diagram.add(ShapeKind::Chip, frame, YuragiSwatch::default());
            diagram.set_chip(id, chip);
            if chip.kind == ChipKind::Cpu
                && let Some(shape) = diagram.shape_mut(id)
            {
                FIRST_PROGRAM.clone_into(&mut shape.code);
            }
            id
        });
        self.select([id]);
        id
    }

    /// Changes what is set in a part. It grows when it has more inputs.
    pub fn set_chip(&mut self, id: ObjectId, chip: Chip) {
        self.change(Some(Change::Chip(id)), |diagram| {
            let Some(was) = diagram.shape(id).and_then(|shape| shape.chip) else { return };
            let grows = chip.size() - was.size();
            if let Some(shape) = diagram.shape_mut(id) {
                let least = YuragiCanvas::SHAPE_MIN;
                let size = (shape.frame.size() + grows).max(vec2(least, least));
                shape.frame = Rect::from_min_size(shape.frame.min, size);
            }
            diagram.set_chip(id, chip);
        });
    }

    /// What a memory has from the start.
    pub fn set_cells(&mut self, id: ObjectId, cells: Vec<u64>) {
        self.change(Some(Change::Chip(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.cells = cells;
            }
        });
    }

    /// The program of a processor.
    pub fn set_code(&mut self, id: ObjectId, code: String) {
        self.change(Some(Change::Chip(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.code = code;
            }
        });
    }

    /// The selection is a circuit where something comes in or out.
    #[must_use]
    pub fn can_make_part(&self) -> bool {
        self.selected_shapes().any(|shape| {
            shape.chip.is_some_and(|chip| chip.kind != ChipKind::Tunnel) && shape.end().is_none()
        }) && self.selected_shapes().any(|shape| shape.end().is_some())
    }

    /// Adds the selected circuit as one part, beside it. The circuit stays.
    pub fn make_part(&mut self) {
        let inner = self.selection_content();
        let Some(bounds) = inner.bounds() else { return };
        let corner = bounds.right_top() + vec2(YuragiCanvas::BESIDE, 0.0);
        let corner = Pos2::new(Snapping::on_grid(corner.x), Snapping::on_grid(corner.y));
        let place = self.free_place(Rect::from_min_size(corner, inner.as_part().0), None);
        let id = self.change(None, |diagram| diagram.add_part(inner, place.min));
        self.select([id]);
        self.camera.glide(|camera| camera.reveal(place));
    }

    /// Puts what a part has inside in the diagram, under it.
    pub fn take_out(&mut self, id: ObjectId) {
        let Some(shape) = self.diagram.shape(id) else { return };
        let Some(inner) = shape.inner.clone() else { return };
        let Some(bounds) = inner.bounds() else { return };
        let corner = shape.frame.left_bottom() + vec2(0.0, YuragiCanvas::BESIDE);
        let by = Pos2::new(Snapping::on_grid(corner.x), Snapping::on_grid(corner.y)) - bounds.min;
        let ids = self.change(None, |diagram| diagram.insert(&inner, by));
        self.select(ids);
        self.camera.glide(|camera| camera.reveal(bounds.translate(by)));
    }

    /// The end of a connector on a shape. A chip gives the first pin that has
    /// nothing yet, or one more line from its output.
    #[must_use]
    pub fn end_on(&self, id: ObjectId, flow: Flow) -> End {
        let Some(shape) = self.diagram.shape(id).filter(|shape| shape.chip.is_some()) else {
            return id.into();
        };
        let is_used = |pin: u32| {
            self.diagram.connectors().iter().any(|one| {
                (one.from == id && one.from_pin == Some(pin))
                    || (one.to == id && one.to_pin == Some(pin))
            })
        };
        let of_flow = || shape.pins.iter().filter(|pin| pin.flow == flow);
        let free = of_flow().find(|pin| !is_used(pin.id)).or_else(|| of_flow().next_back());
        // A probe has no output, and a clock no input: the one there is.
        let pin = free.or_else(|| shape.pins.first());
        End { shape: id, pin: pin.map(|pin| pin.id) }
    }
}
