use super::super::models::{ChipKind, PinId, Signal};
use super::reads::Reads;

/// The parts that take a line to one place or to another.
pub struct Choosing;

impl Choosing {
    /// What each output says, in their order.
    #[must_use]
    pub fn answer(reads: &Reads) -> Vec<Signal> {
        let chip = reads.chip;
        let first = || reads.signal(PinId::FIRST).unwrap_or(Signal::LOOSE);
        let chosen = || reads.number(PinId::CONTROL, 0);
        let ways = || (0..).zip(0..chip.ways()).map(|(index, _): (u32, usize)| index);
        match chip.kind {
            ChipKind::Splitter => (0..chip.inputs)
                .map(|index| {
                    let (low, bits) = chip.portion(index);
                    first().slice(low, bits)
                })
                .collect(),
            ChipKind::Joiner => {
                let part = |index: u8| {
                    let (low, bits) = chip.portion(index);
                    let signal = reads.signal(PinId::FIRST + u32::from(index));
                    signal.unwrap_or(Signal::LOOSE).slice(0, bits).at(low)
                };
                vec![(0..chip.inputs).map(part).fold(Signal::LOOSE, Signal::with)]
            }
            ChipKind::Transceiver => {
                // First what it says to the left, and then to the right.
                let goes_right = reads.is_on(PinId::CONTROL, true);
                match (goes_right, reads.is_on(PinId::CONTROL_B, true)) {
                    (_, Some(false)) => vec![Signal::LOOSE; 2],
                    (Some(true), Some(true)) => vec![Signal::LOOSE, first()],
                    (Some(false), Some(true)) => {
                        vec![reads.signal(PinId::OUT).unwrap_or(Signal::LOOSE), Signal::LOOSE]
                    }
                    _ => vec![Signal::unknown(chip.bits); 2],
                }
            }
            ChipKind::Mux => {
                let one = chosen().and_then(|index| u32::try_from(index).ok());
                vec![one.map_or(Signal::unknown(chip.bits), |index| {
                    reads.signal(PinId::FIRST + index).unwrap_or(Signal::LOOSE)
                })]
            }
            ChipKind::Demux => {
                let to = |index: u32| match chosen() {
                    None => Signal::unknown(chip.bits),
                    Some(one) if one == u64::from(index) => first(),
                    Some(_) => Signal::of(0, chip.bits),
                };
                ways().map(to).collect()
            }
            ChipKind::Decoder => {
                let number = reads.number(PinId::FIRST, 0);
                let is_it = |index: u32| {
                    number.map_or(Signal::unknown(1), |one| Signal::bit(one == u64::from(index)))
                };
                ways().map(is_it).collect()
            }
            // The highest one that is on, and if there is any.
            _ => {
                let mut last = Some(None);
                for index in ways() {
                    match reads.is_on(PinId::FIRST + index, false) {
                        Some(true) => last = Some(Some(index)),
                        Some(false) => {}
                        None => last = None,
                    }
                }
                last.map_or_else(
                    || vec![Signal::unknown(chip.choice), Signal::unknown(1)],
                    |last| {
                        let number = u64::from(last.unwrap_or_default());
                        vec![Signal::of(number, chip.choice), Signal::bit(last.is_some())]
                    },
                )
            }
        }
    }
}
