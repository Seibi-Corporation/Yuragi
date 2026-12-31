//! The part of a diagram that works with signals, while it is used.

use super::super::models::{ObjectId, Reading, Shape, ShapeKind, Signal};
use super::circuit::Circuit;
use super::player::Player;
use super::traces::Traces;
use super::truth_table::TruthTable;

/// How many times the clocks can change between two frames. A very fast one
/// jumps over the rest.
const MOST_EDGES: u32 = 512;
/// Lamps that move switches that move lamps have to end.
const MOST_ROUNDS: u32 = 8;

impl Player {
    #[must_use]
    pub const fn circuit(&self) -> Option<&Circuit> {
        self.circuit.as_ref()
    }

    /// Goes to a moment without jumping over any change of a clock.
    pub(super) fn run_clocks(&mut self, until: f64) {
        for _ in 0..MOST_EDGES {
            let Some(circuit) = &mut self.circuit else { return };
            let Some(edge) = circuit.next_edge().filter(|edge| *edge <= until) else { break };
            circuit.go_to(edge);
            self.run_circuit();
        }
        if let Some(circuit) = &mut self.circuit {
            circuit.go_to(until);
            self.run_circuit();
        }
    }

    /// Stops the time, or lets it go on.
    pub const fn pause(&mut self, is_paused: bool) {
        self.is_paused = is_paused;
    }

    #[must_use]
    pub const fn is_paused(&self) -> bool {
        self.is_paused
    }

    pub const fn set_pace(&mut self, pace: f32) {
        self.pace = pace;
    }

    #[must_use]
    pub const fn pace(&self) -> f32 {
        self.pace
    }

    #[must_use]
    pub const fn now(&self) -> f64 {
        self.now
    }

    /// Goes to the next change of a clock, and stays there.
    pub fn step(&mut self) {
        self.is_paused = true;
        if let Some(edge) = self.circuit.as_ref().and_then(Circuit::next_edge) {
            self.now = edge;
            self.go_on_now();
        }
    }

    #[must_use]
    pub const fn traces(&self) -> &Traces {
        &self.traces
    }

    /// Puts what comes in as in a row of a truth table.
    pub fn put(&mut self, table: &TruthTable, row: usize) {
        for (index, id) in table.inputs.iter().enumerate() {
            let is_on = table.is_on(row, index);
            if self.diagram.shape(*id).is_some_and(|shape| shape.chip.is_some()) {
                self.hold(*id, is_on);
            } else {
                self.slide(*id, if is_on { Shape::FULL } else { 0.0 });
            }
        }
    }

    /// What goes through a pin.
    #[must_use]
    pub fn reading(&self, id: ObjectId, pin: Option<u32>) -> Option<(Reading, u8)> {
        let (signal, bits) = self.circuit.as_ref()?.at(id, pin)?;
        Some((signal.read(bits), bits))
    }

    /// Something that is held down, or let go.
    pub fn hold(&mut self, id: ObjectId, is_down: bool) {
        self.hold_cube(id, is_down);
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
                if let Some(circuit) = &self.circuit {
                    self.traces.look(circuit);
                }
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
