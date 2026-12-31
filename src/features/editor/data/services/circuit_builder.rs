use std::collections::{BTreeSet, HashMap};

use super::super::models::{
    Chip, ChipKind, Connector, Diagram, Flow, ObjectId, PinPlan, Shape, ShapeKind, Signal,
};
use super::circuit::{Circuit, CircuitPart, Line, PartPin};
use super::memory::Keep;

/// One end of a connector. A shape without pins is a point by itself.
type Place = (ObjectId, Option<u32>);

/// Puts together the places that are the same line.
#[derive(Default)]
struct Joints {
    parents: Vec<usize>,
    places: HashMap<Place, usize>,
}

impl Joints {
    fn number(&mut self, place: Place) -> usize {
        let new = self.parents.len();
        let number = *self.places.entry(place).or_insert(new);
        if number == new {
            self.parents.push(new);
        }
        number
    }

    fn root(&self, mut number: usize) -> usize {
        while self.parents[number] != number {
            number = self.parents[number];
        }
        number
    }

    fn join(&mut self, one: Place, two: Place) {
        let (one, two) = (self.number(one), self.number(two));
        let (one, two) = (self.root(one), self.root(two));
        self.parents[one] = two;
    }
}

impl Circuit {
    /// The circuit of a diagram, or `None` when nothing in it works with
    /// signals.
    #[must_use]
    pub fn of(diagram: &Diagram) -> Option<Self> {
        let chips = || diagram.shapes().iter().filter_map(|shape| Some((shape, shape.chip?)));
        chips().next()?;
        let mut joints = Joints::default();
        for (shape, chip) in chips() {
            for pin in &shape.pins {
                joints.number((shape.id, Some(pin.id)));
            }
            // The tunnels with the same name are one line.
            if chip.kind == ChipKind::Tunnel && !shape.text.is_empty() {
                let same = chips().find(|(other, chip)| {
                    chip.kind == ChipKind::Tunnel && other.text == shape.text
                });
                if let Some((other, _)) = same {
                    joints.join((other.id, Some(1)), (shape.id, Some(1)));
                }
            }
        }
        for one in diagram.connectors() {
            let Connector { from, to, from_pin, to_pin, .. } = one;
            joints.join((*from, *from_pin), (*to, *to_pin));
        }
        let mut circuit = Self::default();
        let mut numbers: HashMap<usize, Line> = HashMap::new();
        let places: BTreeSet<_> = joints.places.keys().copied().collect();
        for place in places {
            let root = joints.root(joints.places[&place]);
            let line = *numbers.entry(root).or_insert_with(|| circuit.add_line());
            circuit.pins.insert(place, line);
            circuit.joined[line] += 1;
        }
        for (shape, chip) in chips() {
            circuit.add_chip(shape, chip);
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
        self.pulls.push(Signal::LOOSE);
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
        // The two ends of a transceiver do both things.
        let is_both =
            |plan: &PinPlan| chip.kind == ChipKind::Transceiver && plan.side.is_horizontal();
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
        let resistor = match chip.kind {
            ChipKind::PullUp => Some(Signal::of(u64::MAX, Signal::MOST_BITS)),
            ChipKind::PullDown => Some(Signal::of(0, Signal::MOST_BITS)),
            _ => None,
        };
        for (output, line) in
            outputs.iter().enumerate().filter_map(|(index, pin)| Some((index, pin.line?)))
        {
            match resistor {
                Some(resistor) => self.pulls[line] = self.pulls[line].with(resistor),
                None => self.writers[line].push((index, output)),
            }
        }
        let says = vec![Signal::LOOSE; outputs.len()];
        let keep = Keep::new(&chip, &shape.cells);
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
