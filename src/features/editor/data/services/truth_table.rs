use super::super::models::{ChipKind, Diagram, ObjectId, PinId, Reading, ShapeKind};
use super::circuit::Circuit;

/// What comes out of a circuit for everything that can come in.
#[derive(Debug, Clone, PartialEq)]
pub struct TruthTable {
    /// From top to bottom. The first one is the one that changes the least.
    pub inputs: Vec<ObjectId>,
    pub outputs: Vec<ObjectId>,
    /// The outputs of each row. The number of the row is what comes in.
    pub rows: Vec<Vec<Reading>>,
    pub remembers: bool,
}

impl TruthTable {
    pub const MOST_INPUTS: usize = 8;

    /// What a person turns on, and what shows the answer.
    #[must_use]
    pub fn ends(diagram: &Diagram, circuit: &Circuit) -> [Vec<ObjectId>; 2] {
        let mut shapes: Vec<_> = diagram.shapes().iter().collect();
        shapes.sort_by(|a, b| a.frame.top().total_cmp(&b.frame.top()));
        let outside: Vec<_> = circuit.outside().collect();
        let shown: Vec<_> = circuit.shown().collect();
        let kind = |id| diagram.shape(id).and_then(|shape| Some(shape.chip?.kind));
        let ids = || shapes.iter().map(|shape| shape.id);
        let inputs = ids().filter(|id| {
            let is_slider = diagram.shape(*id).is_some_and(|one| one.kind == ShapeKind::Slider);
            (outside.contains(id) && !is_slider) || kind(*id) == Some(ChipKind::Push)
        });
        let outputs = ids().filter(|id| {
            shown.contains(id) || matches!(kind(*id), Some(ChipKind::Probe | ChipKind::Digits))
        });
        [inputs.collect(), outputs.collect()]
    }

    /// Nothing when there is no circuit. Without rows when it is too large.
    #[must_use]
    pub fn of(diagram: &Diagram) -> Option<Self> {
        let empty = Circuit::of(diagram)?;
        let [inputs, outputs] = Self::ends(diagram, &empty);
        let remembers = empty.remembers();
        let mut table = Self { inputs, outputs, rows: Vec::new(), remembers };
        if table.inputs.len() > Self::MOST_INPUTS {
            return Some(table);
        }
        for row in 0..1_usize << table.inputs.len() {
            // Each row starts from nothing, or one could change the next one.
            let mut circuit = empty.clone();
            for (index, id) in table.inputs.iter().enumerate() {
                let is_on = table.is_on(row, index);
                circuit.set_outside(*id, f64::from(u8::from(is_on)));
                circuit.press(*id, is_on);
            }
            circuit.settle();
            let read = |id: &ObjectId| {
                let pin = diagram.shape(*id).and_then(|one| one.chip).map(|_| PinId::FIRST);
                circuit.at(*id, pin).map_or(Reading::Loose, |(signal, bits)| signal.read(bits))
            };
            table.rows.push(table.outputs.iter().map(read).collect());
        }
        Some(table)
    }

    /// If an input is on in a row.
    #[must_use]
    pub const fn is_on(&self, row: usize, input: usize) -> bool {
        row >> (self.inputs.len() - 1 - input) & 1 == 1
    }
}
