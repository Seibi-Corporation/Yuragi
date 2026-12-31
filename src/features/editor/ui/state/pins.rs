//! The places where connectors arrive, and the drag that joins them.

use egui::{Pos2, Rect};

use super::super::super::data::models::{End, Flow, ObjectId, Pin, Side};
use super::super::super::data::services::Snapping;
use super::{Change, EditorState};
use crate::core::theme::YuragiCanvas;

impl EditorState {
    /// The pin at a point of the diagram, from the shapes on top.
    #[must_use]
    pub fn pin_at(&self, place: Pos2) -> Option<End> {
        let reach = YuragiCanvas::HANDLE_HIT / 2.0 / self.camera.zoom();
        self.diagram.shapes().iter().rev().find_map(|shape| {
            let is_near = |pin: &&Pin| pin.place(shape.frame).distance(place) <= reach;
            let pin = shape.pins.iter().find(is_near)?;
            Some(End { shape: shape.id, pin: Some(pin.id) })
        })
    }

    /// Adds a pin on the left when it goes in, or on the right when it goes
    /// out, and gives the ones of that side the same room.
    pub fn add_pin(&mut self, id: ObjectId, flow: Flow) {
        let Some(mut pins) = self.diagram.shape(id).map(|shape| shape.pins.clone()) else { return };
        let side = if flow == Flow::In { Side::Left } else { Side::Right };
        let new = pins.iter().map(|pin| pin.id).max().map_or(1, |last| last.saturating_add(1));
        pins.push(Pin { id: new, name: String::new(), flow, side, along: 0.5 });
        let mut count = 1.0;
        for _ in pins.iter().filter(|pin| pin.side == side) {
            count += 1.0;
        }
        let mut place = 0.0;
        for pin in pins.iter_mut().filter(|pin| pin.side == side) {
            place += 1.0;
            pin.along = place / count;
        }
        self.change(None, |diagram| diagram.set_pins(id, pins));
    }

    /// Changes one pin. What is changed in a row is one step.
    pub fn set_pin(&mut self, id: ObjectId, pin: &Pin) {
        let Some(mut pins) = self.diagram.shape(id).map(|shape| shape.pins.clone()) else { return };
        if let Some(old) = pins.iter_mut().find(|old| old.id == pin.id) {
            old.clone_from(pin);
        }
        self.change(Some(Change::Pin(id, pin.id)), |diagram| diagram.set_pins(id, pins));
    }

    pub fn remove_pin(&mut self, id: ObjectId, pin: u32) {
        let Some(mut pins) = self.diagram.shape(id).map(|shape| shape.pins.clone()) else { return };
        pins.retain(|one| one.id != pin);
        self.change(None, |diagram| diagram.set_pins(id, pins));
    }

    /// On a pin or a shape it joins both; on nothing, it adds the shape that is
    /// missing.
    pub(super) fn finish_connector(&mut self, from: End, pointer: Pos2, target: Option<ObjectId>) {
        let flow = |end: End| self.diagram.shape(end.shape)?.pin(end.pin).map(|pin| pin.flow);
        let wanted = if flow(from) == Some(Flow::In) { Flow::Out } else { Flow::In };
        let target = self.pin_at(pointer).or_else(|| target.map(|id| self.end_on(id, wanted)));
        if let Some(target) = target {
            // Drawn from the end to the start, it still goes the right way.
            let is_backwards = match (flow(from), flow(target)) {
                (Some(Flow::In), other) => other != Some(Flow::In),
                (None, Some(Flow::Out)) => true,
                _ => false,
            };
            let (from, to) = if is_backwards { (target, from) } else { (from, target) };
            self.change(None, |diagram| diagram.connect(from, to));
            return;
        }
        let frame = self.diagram.shape(from.shape).map(|shape| shape.frame);
        let Some(size) = frame.map(|frame| frame.size()) else { return };
        let corner = pointer - size / 2.0;
        let corner = Pos2::new(Snapping::on_grid(corner.x), Snapping::on_grid(corner.y));
        self.add_connected(from, Rect::from_min_size(corner, size));
    }
}
