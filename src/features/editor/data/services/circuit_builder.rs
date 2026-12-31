use std::collections::{BTreeSet, HashMap};

use super::super::models::{
    Chip, ChipKind, Diagram, Flow, PinId, PinPlan, Shape, ShapeKind, Signal,
};
use super::circuit::{Circuit, CircuitPart, Line, PartPin};
use super::flat_circuit::FlatCircuit;
use super::joints::Joints;
use super::memory::Keep;

impl Circuit {
    /// The circuit of a diagram, or `None` when nothing in it works with
    /// signals.
    #[must_use]
    pub fn of(diagram: &Diagram) -> Option<Self> {
        if !diagram.shapes().iter().any(|shape| shape.chip.is_some()) {
            return None;
        }
        let flat = FlatCircuit::of(diagram);
        let mut joints = Joints::default();
        for (shape, pin) in
            flat.parts.iter().flat_map(|shape| shape.pins.iter().map(move |pin| (shape, pin)))
        {
            joints.number((shape.id, Some(pin.id)));
        }
        for (one, two) in &flat.joined {
            joints.join(*one, *two);
        }
        // The two ends of a coil are the same line, for signals.
        for coil in flat.parts.iter().filter(|shape| is(shape, ChipKind::Inductor)) {
            joints.join((coil.id, Some(PinId::FIRST)), (coil.id, Some(PinId::OUT)));
        }
        let mut circuit = Self::default();
        let mut numbers: HashMap<usize, Line> = HashMap::new();
        let places: BTreeSet<_> = joints.places.keys().copied().collect();
        for place in places {
            let root = joints.root(joints.places[&place]);
            let line = *numbers.entry(root).or_insert_with(|| circuit.add_line());
            circuit.pins.insert(place, line);
            // What only passes it along is nobody at the other end.
            circuit.joined[line] += usize::from(!flat.passes.contains(&place.0));
        }
        for shape in &flat.parts {
            if let Some(chip) = shape.chip {
                circuit.add_chip(shape, chip);
            }
        }
        circuit.forget_other_lines(diagram);
        circuit.awake = (0..circuit.parts.len()).collect();
        for line in 0..circuit.lines.len() {
            circuit.hear(line);
        }
        Some(circuit)
    }

    fn add_line(&mut self) -> Line {
        self.lines.push(Signal::LOOSE);
        self.widths.push(1);
        self.joined.push(0);
        self.strong.push(Signal::LOOSE);
        self.writers.push(Vec::new());
        self.readers.push(Vec::new());
        self.lines.len() - 1
    }

    fn add_chip(&mut self, shape: &Shape, chip: Chip) {
        let index = self.parts.len();
        let plan = chip.plan();
        // More than its own pin is there.
        let is_joined = |line: &Line| self.joined[*line] > 1;
        let pin = |plan: &PinPlan| {
            let line = self.pins.get(&(shape.id, Some(plan.id))).copied();
            PartPin { id: plan.id, line: line.filter(is_joined), bits: plan.bits }
        };
        // The two ends of these do both things.
        let is_two_way = matches!(chip.kind, ChipKind::Transceiver | ChipKind::Resistor);
        let is_both = |plan: &PinPlan| is_two_way && plan.side.is_horizontal();
        let inputs = plan.iter().filter(|plan| plan.flow == Flow::In || is_both(plan));
        let inputs: Vec<_> = inputs.map(pin).collect();
        let outputs = plan.iter().filter(|plan| plan.flow == Flow::Out || is_both(plan));
        let mut outputs: Vec<_> = outputs.map(pin).collect();
        for one in &mut outputs {
            one.line = self.pins.get(&(shape.id, Some(one.id))).copied();
        }
        for (line, bits) in
            inputs.iter().chain(&outputs).filter_map(|pin| Some((pin.line?, pin.bits)))
        {
            self.widths[line] = self.widths[line].max(bits);
        }
        for line in inputs.iter().filter_map(|pin| pin.line) {
            self.readers[line].push(index);
        }
        for (output, line) in
            outputs.iter().enumerate().filter_map(|(index, pin)| Some((index, pin.line?)))
        {
            self.writers[line].push((index, output));
        }
        let says = vec![Signal::LOOSE; outputs.len()];
        let keep = Keep::new(&chip, shape);
        self.parts.push(CircuitPart { id: shape.id, chip, inputs, outputs, says, keep });
    }

    /// The lamps and the switches take part only where a line has a chip. The
    /// rest go on by themselves, as always.
    fn forget_other_lines(&mut self, diagram: &Diagram) {
        let of_chips: BTreeSet<Line> =
            self.pins.iter().filter(|((_, pin), _)| pin.is_some()).map(|(_, line)| *line).collect();
        for shape in diagram.shapes().iter().filter(|shape| shape.chip.is_none()) {
            let Some(line) = self.pins.get(&(shape.id, None)).copied() else { continue };
            if !of_chips.contains(&line) {
                continue;
            }
            match shape.kind {
                ShapeKind::Switch | ShapeKind::Slider | ShapeKind::Button => {
                    let bits = self.widths[line];
                    self.outside.insert(shape.id, (line, Signal::of(0, bits)));
                }
                ShapeKind::Lamp | ShapeKind::Meter => self.shown.push((shape.id, line)),
                _ => {}
            }
        }
    }
}

fn is(shape: &Shape, kind: ChipKind) -> bool {
    shape.chip.is_some_and(|chip| chip.kind == kind)
}
