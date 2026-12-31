use super::super::models::{Chip, Signal};
use super::circuit::{Line, PartPin};

/// What a part finds in its lines at one moment.
#[derive(Clone, Copy)]
pub struct Reads<'a> {
    pub chip: &'a Chip,
    pub(super) pins: &'a [PartPin],
    pub(super) lines: &'a [Signal],
    /// The same without what the resistors say.
    pub(super) strong: &'a [Signal],
}

impl Reads<'_> {
    /// What comes through a pin. `None` when nothing is joined to it.
    #[must_use]
    pub fn signal(&self, id: u32) -> Option<Signal> {
        let line: Line = self.pins.iter().find(|pin| pin.id == id)?.line?;
        Some(self.lines[line])
    }

    /// The same without what the resistors say, or two of them would keep each
    /// other talking.
    #[must_use]
    pub fn strong(&self, id: u32) -> Option<Signal> {
        let line: Line = self.pins.iter().find(|pin| pin.id == id)?.line?;
        Some(self.strong[line])
    }

    /// The number of a pin, or this one when nothing is joined to it. `None`
    /// when it is not known.
    #[must_use]
    pub fn number(&self, id: u32, otherwise: u64) -> Option<u64> {
        let Some(pin) = self.pins.iter().find(|pin| pin.id == id) else { return Some(otherwise) };
        pin.line.map_or(Some(otherwise), |line| self.lines[line].value(pin.bits))
    }

    #[must_use]
    pub fn is_on(&self, id: u32, otherwise: bool) -> Option<bool> {
        self.number(id, u64::from(otherwise)).map(|value| value != 0)
    }

    /// All the ones that are joined, by the order of the pins.
    #[must_use]
    pub fn joined(&self) -> Vec<Signal> {
        self.pins.iter().filter_map(|pin| Some(self.lines[pin.line?])).collect()
    }
}
