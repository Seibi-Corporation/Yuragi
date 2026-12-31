use std::collections::VecDeque;

use super::super::models::{ChipKind, Diagram, ObjectId, PinId, Reading, Signal};
use super::circuit::Circuit;

/// How a line went, from the start of a test.
#[derive(Debug, Clone, PartialEq)]
pub struct Trace {
    pub id: ObjectId,
    pin: Option<u32>,
    pub bits: u8,
    /// When it changed and to what. The oldest ones are forgotten.
    pub changes: VecDeque<(f64, Reading)>,
}

/// The lines that a person can follow: where something comes in, the clocks,
/// the probes and the lamps.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Traces {
    pub all: Vec<Trace>,
}

const MOST_CHANGES: usize = 1024;

impl Traces {
    #[must_use]
    pub fn of(diagram: &Diagram, circuit: &Circuit) -> Self {
        let mut shapes: Vec<_> = diagram.shapes().iter().collect();
        shapes.sort_by(|a, b| a.frame.top().total_cmp(&b.frame.top()));
        // First what comes in, as in any book.
        let outputs: Vec<_> = circuit.shown().collect();
        let inputs: Vec<_> = circuit.outside().collect();
        let order = |id: ObjectId, kind: Option<ChipKind>| match kind {
            Some(ChipKind::Clock) => Some((0, Some(PinId::OUT))),
            Some(ChipKind::Push | ChipKind::Wave | ChipKind::Dip | ChipKind::Keypad) => {
                Some((1, Some(PinId::OUT)))
            }
            Some(ChipKind::Probe | ChipKind::Digits) => Some((2, Some(PinId::FIRST))),
            None if inputs.contains(&id) => Some((1, None)),
            None if outputs.contains(&id) => Some((2, None)),
            _ => None,
        };
        let mut all: Vec<_> = shapes
            .into_iter()
            .filter_map(|shape| {
                let (order, pin) = order(shape.id, shape.chip.map(|chip| chip.kind))?;
                let (_, bits) = circuit.at(shape.id, pin)?;
                Some((order, Trace { id: shape.id, pin, bits, changes: VecDeque::new() }))
            })
            .collect();
        all.sort_by_key(|(order, _)| *order);
        Self { all: all.into_iter().map(|(_, trace)| trace).collect() }
    }

    pub fn look(&mut self, circuit: &Circuit) {
        for trace in &mut self.all {
            let signal =
                circuit.at(trace.id, trace.pin).map_or(Signal::LOOSE, |(signal, _)| signal);
            let reading = signal.read(trace.bits);
            if trace.changes.back().is_some_and(|(_, was)| *was == reading) {
                continue;
            }
            if trace.changes.len() == MOST_CHANGES {
                trace.changes.pop_front();
            }
            trace.changes.push_back((circuit.now(), reading));
        }
    }
}
