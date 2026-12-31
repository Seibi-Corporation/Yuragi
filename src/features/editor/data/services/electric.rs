use super::super::models::{ChipKind, PinId, Signal};
use super::reads::Reads;

/// The electric parts, seen as what they do with a signal.
pub struct Electric;

impl Electric {
    /// What each output says.
    #[must_use]
    pub fn answer(reads: &Reads, outputs: usize) -> Vec<Signal> {
        let from = |pin| reads.signal(pin).unwrap_or(Signal::LOOSE);
        // Lets the line of a pin through, while something is so.
        let pass = |is_open: Option<bool>, pin| match is_open {
            Some(true) => from(pin),
            Some(false) => Signal::LOOSE,
            None => Signal::unknown(1),
        };
        let gate = |pin| reads.signal(pin).and_then(|signal| signal.value(1)).map(|bit| bit == 1);
        match reads.chip.kind {
            ChipKind::Nmos => vec![pass(gate(PinId::FIRST), PinId::SECOND)],
            ChipKind::Pmos => vec![pass(gate(PinId::FIRST).map(|on| !on), PinId::SECOND)],
            ChipKind::Transmission => vec![pass(gate(PinId::CONTROL), PinId::FIRST)],
            // A coil with nothing rests.
            ChipKind::Relay => {
                let is_on = gate(PinId::CONTROL).unwrap_or(false);
                [is_on, !is_on].map(|is_open| pass(Some(is_open), PinId::FIRST)).to_vec()
            }
            ChipKind::Diode => match from(PinId::FIRST).value(1) {
                Some(1) => vec![Signal::bit(true)],
                _ => vec![Signal::LOOSE],
            },
            // First what it says to the left, and then to the right.
            ChipKind::Resistor => {
                let strong = |pin| reads.strong(pin).unwrap_or(Signal::LOOSE);
                vec![strong(PinId::OUT), strong(PinId::FIRST)]
            }
            ChipKind::Battery => vec![Signal::bit(false), Signal::bit(true)],
            _ => vec![Signal::LOOSE; outputs],
        }
    }
}
