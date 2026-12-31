//! A circuit that is used as one part of another one.

use std::sync::Arc;

use egui::{Rect, Vec2, vec2};

use super::{Chip, ChipKind, Diagram, Flow, ObjectId, Pin, Shape, ShapeKind, Side};
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

impl Shape {
    /// If something comes in or out by it when its circuit is one part.
    #[must_use]
    pub fn end(&self) -> Option<Flow> {
        match (self.kind, self.chip) {
            (ShapeKind::Switch | ShapeKind::Button | ShapeKind::Slider, _) => Some(Flow::In),
            (ShapeKind::Lamp | ShapeKind::Meter, _) => Some(Flow::Out),
            (_, Some(chip)) => match chip.kind {
                ChipKind::Push => Some(Flow::In),
                ChipKind::Probe => Some(Flow::Out),
                // The line of one that comes in is on its right.
                ChipKind::Tunnel if chip.is_reversed => Some(Flow::In),
                ChipKind::Tunnel => Some(Flow::Out),
                _ => None,
            },
            _ => None,
        }
    }
}

impl Diagram {
    /// What comes in and out of it when it is one part: its switches, buttons
    /// and tunnels, and its lamps and probes. The number of each pin is the one
    /// of its object, so it stays when the rest changes.
    #[must_use]
    pub fn ends(&self) -> Vec<(ObjectId, String, Flow)> {
        let mut shapes: Vec<_> = self.shapes().iter().collect();
        shapes.sort_by(|a, b| {
            let place = |frame: Rect| (frame.top(), frame.left());
            place(a.frame).partial_cmp(&place(b.frame)).unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut ends: Vec<(ObjectId, String, Flow)> = Vec::new();
        for shape in shapes {
            let Some(flow) = shape.end() else { continue };
            let name = if shape.text.is_empty() { &shape.name } else { &shape.text };
            // The tunnels with one name are one line.
            let is_again = shape.chip.is_some_and(|chip| chip.kind == ChipKind::Tunnel)
                && ends.iter().any(|(_, other, _)| other == name);
            if !is_again {
                ends.push((shape.id, name.clone(), flow));
            }
        }
        ends
    }

    /// How big it is as one part, and its pins.
    #[must_use]
    pub fn as_part(&self) -> (Vec2, Vec<Pin>) {
        let ends = self.ends();
        let count = |flow: Flow| ends.iter().filter(|(.., one)| *one == flow).count();
        let small = |count: usize| f32::from(u16::try_from(count).unwrap_or(u16::MAX));
        let rows = small(count(Flow::In).max(count(Flow::Out)).max(2));
        let mut seen = [0_usize; 2];
        let pins = ends.iter().map(|(id, name, flow)| {
            let index = &mut seen[usize::from(*flow == Flow::Out)];
            let along = (small(*index) + 0.5) / small(count(*flow));
            *index += 1;
            let side = if *flow == Flow::In { Side::Left } else { Side::Right };
            let name = name.chars().take(YuragiCanvas::CHIP_OWN_NAME).collect();
            Pin { id: id.0, name, flow: *flow, side, along }
        });
        let pins = pins.collect();
        (vec2(YuragiCanvas::CHIP_OWN, rows * YuragiCanvas::CHIP_CARD_GAP), pins)
    }

    /// Adds a circuit as one part.
    pub fn add_part(&mut self, inner: Self, corner: egui::Pos2) -> ObjectId {
        let (size, pins) = inner.as_part();
        let frame = Rect::from_min_size(corner, size);
        let id = self.add(ShapeKind::Chip, frame, YuragiSwatch::default());
        if let Some(shape) = self.shape_mut(id) {
            shape.chip = Some(Chip::new(ChipKind::Own));
            shape.pins = pins;
            shape.inner = Some(Arc::new(inner));
        }
        id
    }
}
