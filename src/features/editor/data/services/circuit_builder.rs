use std::collections::{BTreeSet, HashMap};

use super::super::models::{
    Chip, ChipKind, Connector, Diagram, Flow, ObjectId, Shape, ShapeKind, Signal,
};
use super::circuit::{Circuit, CircuitPart, Line};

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
        let line = |pin: u32| self.pins.get(&(shape.id, Some(pin))).copied();
        // More than its own pin is there.
        let is_joined = |line: &Line| self.joined[*line] > 1;
        let ins = shape.pins.iter().filter(|pin| pin.flow == Flow::In && pin.id < Chip::OUT);
        let inputs: Vec<_> = ins.map(|pin| line(pin.id).filter(is_joined)).collect();
        let control = line(Chip::CONTROL).filter(is_joined);
        let output = line(Chip::OUT);
        for one in inputs.iter().chain([&control]).flatten() {
            self.readers[*one].push(index);
        }
        for one in inputs.iter().chain([&output]).flatten() {
            let bits =
                if chip.kind == ChipKind::Schmitt && Some(*one) == output { 1 } else { chip.bits };
            self.widths[*one] = self.widths[*one].max(bits);
        }
        if let Some(output) = output {
            let resistor = match chip.kind {
                ChipKind::PullUp => Some(Signal::of(u64::MAX, Signal::MOST_BITS)),
                ChipKind::PullDown => Some(Signal::of(0, Signal::MOST_BITS)),
                _ => None,
            };
            match resistor {
                Some(resistor) => self.pulls[output] = self.pulls[output].with(resistor),
                None => self.writers[output].push(index),
            }
        }
        let says = Signal::LOOSE;
        self.parts.push(CircuitPart { id: shape.id, chip, inputs, control, output, says });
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
