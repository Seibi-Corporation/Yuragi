//! The part of a diagram that works with signals, while it is used.

use super::super::models::{ObjectId, Reading, Shape, ShapeKind, Signal};
use super::circuit::Circuit;
use super::player::Player;

/// Lamps that move switches that move lamps have to end.
const MOST_ROUNDS: u32 = 8;

impl Player {
    #[must_use]
    pub const fn circuit(&self) -> Option<&Circuit> {
        self.circuit.as_ref()
    }

    /// What goes through a pin.
    #[must_use]
    pub fn reading(&self, id: ObjectId, pin: Option<u32>) -> Option<(Reading, u8)> {
        let (signal, bits) = self.circuit.as_ref()?.at(id, pin)?;
        Some((signal.read(bits), bits))
    }

    /// Something that is held down, or let go.
    pub fn hold(&mut self, id: ObjectId, is_down: bool) {
        if let Some(circuit) = &mut self.circuit {
            circuit.press(id, is_down);
            self.run_circuit();
        }
    }

    /// The keys of a device that are down now, one in each bit.
    pub fn set_keys(&mut self, id: ObjectId, keys: u64) {
        if let Some(circuit) = &mut self.circuit {
            circuit.set_keys(id, keys);
            self.run_circuit();
        }
    }

    pub fn type_in(&mut self, id: ObjectId, letters: &[u8]) {
        if let Some(circuit) = &mut self.circuit {
            circuit.type_in(id, letters.iter().copied());
            self.run_circuit();
        }
    }

    /// Takes what the switches say to the circuit, and what the circuit says to
    /// the lamps.
    pub(super) fn run_circuit(&mut self) {
        for _ in 0..MOST_ROUNDS {
            let Some(circuit) = &mut self.circuit else { return };
            for shape in self.diagram.shapes() {
                if matches!(shape.kind, ShapeKind::Switch | ShapeKind::Slider | ShapeKind::Button) {
                    circuit.set_outside(shape.id, f64::from(shape.level / Shape::FULL));
                }
            }
            circuit.settle();
            let levels = circuit.levels();
            let mut happened = Vec::new();
            for (id, level) in levels {
                happened.extend(self.set_level(id, small(level) * Shape::FULL));
            }
            if happened.is_empty() {
                return;
            }
            self.answer(happened);
        }
    }

    /// What a button turns: its own light, when it is joined to a circuit.
    pub(super) fn is_in_circuit(&self, id: ObjectId) -> bool {
        self.circuit.as_ref().is_some_and(|circuit| circuit.outside.contains_key(&id))
    }

    /// What a part shows on itself, as the number of a probe.
    #[must_use]
    pub fn shown(&self, id: ObjectId) -> Option<(Signal, u8)> {
        self.circuit.as_ref()?.at(id, Some(1))
    }
}

#[expect(clippy::cast_possible_truncation, reason = "between zero and one")]
const fn small(level: f64) -> f32 {
    level as f32
}
