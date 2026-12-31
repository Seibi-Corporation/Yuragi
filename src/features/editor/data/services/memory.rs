use super::super::models::{Chip, ChipKind, PinId, Shape, Signal};
use super::processor::Processor;
use super::reads::Reads;

/// What a part keeps from one moment to the next.
#[derive(Debug, Clone, PartialEq)]
pub struct Keep {
    /// How its clock was. Nothing before the first look, so a clock that starts
    /// up there is not one that went up.
    clock: Option<bool>,
    /// `None` when what came in was not known.
    pub value: Option<u64>,
    pub cells: Vec<u64>,
    pub processor: Option<Box<Processor>>,
}

impl Keep {
    #[must_use]
    pub fn new(chip: &Chip, shape: &Shape) -> Self {
        let count = match chip.kind {
            ChipKind::Bank | ChipKind::Ram | ChipKind::Rom | ChipKind::Matrix => chip.ways(),
            _ => 0,
        };
        let mask = Signal::mask(chip.bits);
        let mut cells: Vec<_> = shape.cells.iter().map(|cell| cell & mask).collect();
        cells.resize(count, 0);
        let processor =
            (chip.kind == ChipKind::Cpu).then(|| Box::new(Processor::new(chip, &shape.code)));
        Self { clock: None, value: Some(0), cells, processor }
    }

    /// The clock went up just now.
    pub(super) fn ticks(&mut self, reads: &Reads) -> bool {
        let Some(now) = reads.is_on(PinId::CLOCK, false) else { return false };
        self.clock.replace(now) == Some(false) && now
    }
}

impl Keep {
    /// Takes the number that comes to the place that an address tells.
    pub(super) fn write(&mut self, reads: &Reads, pin: u32) {
        if reads.is_on(PinId::WRITE, false) == Some(true)
            && let Some(index) = place(reads, pin)
            && let Some(value) = reads.number(PinId::FIRST, 0)
            && let Some(cell) = self.cells.get_mut(index)
        {
            *cell = value;
        }
    }
}

/// The parts that remember.
pub struct Memory;

impl Memory {
    /// What each output says, in their order.
    #[must_use]
    pub fn answer(reads: &Reads, keep: &mut Keep) -> Vec<Signal> {
        let ticks = keep.ticks(reads);
        let bits = reads.chip.bits;
        let shown = |value: Option<u64>, bits| {
            value.map_or(Signal::unknown(bits), |value| Signal::of(value, bits))
        };
        match reads.chip.kind {
            kind if kind.is_flip() => {
                Self::flip(reads, keep, ticks);
                let opposite = keep.value.map(|value| value ^ 1);
                vec![shown(keep.value, 1), shown(opposite, 1)]
            }
            ChipKind::Register => {
                if Self::is_free(reads, keep) && ticks {
                    keep.value = reads.number(PinId::FIRST, 0);
                }
                vec![shown(keep.value, bits)]
            }
            ChipKind::ShiftRegister => {
                if Self::is_free(reads, keep) && ticks {
                    let new = reads.number(PinId::FIRST, 0);
                    let both = keep.value.zip(new);
                    keep.value = both.map(|(was, new)| (was << 1 | new) & Signal::mask(bits));
                }
                let last = keep.value.map(|value| value >> (bits - 1));
                vec![shown(keep.value, bits), shown(last, 1)]
            }
            ChipKind::Counter => Self::count(reads, keep, ticks),
            ChipKind::Bank => {
                if ticks {
                    keep.write(reads, PinId::WRITE_ADDRESS);
                }
                let read = |pin| shown(cell(reads, pin, keep), bits);
                vec![read(PinId::ADDRESS), read(PinId::ADDRESS_B)]
            }
            ChipKind::Ram | ChipKind::Rom => {
                if ticks {
                    keep.write(reads, PinId::ADDRESS);
                }
                vec![shown(cell(reads, PinId::ADDRESS, keep), bits)]
            }
            _ => Self::queue(reads, keep, ticks),
        }
    }

    /// Clears it if it has to. Says if it can take something new.
    fn is_free(reads: &Reads, keep: &mut Keep) -> bool {
        if reads.is_on(PinId::CLEAR, false) == Some(true) {
            keep.value = Some(0);
            keep.cells.clear();
            return false;
        }
        reads.is_on(PinId::ENABLE, true) == Some(true)
    }

    fn flip(reads: &Reads, keep: &mut Keep, ticks: bool) {
        let kind = reads.chip.kind;
        let is_open = match kind {
            ChipKind::LatchSr | ChipKind::LatchD => true,
            _ => ticks,
        };
        if !Self::is_free(reads, keep) || !is_open {
            return;
        }
        let was = keep.value;
        keep.value = match kind {
            ChipKind::LatchD | ChipKind::FlipD => reads.number(PinId::FIRST, 0),
            ChipKind::FlipT => was.zip(reads.number(PinId::FIRST, 1)).map(|(was, turn)| was ^ turn),
            _ => {
                let both = [PinId::SET, PinId::RESET].map(|pin| reads.is_on(pin, false));
                match both {
                    [Some(false), Some(false)] => was,
                    [Some(true), Some(false)] => Some(1),
                    [Some(false), Some(true)] => Some(0),
                    [Some(true), Some(true)] if kind == ChipKind::FlipJk => {
                        was.map(|value| value ^ 1)
                    }
                    // Told two things at once, nobody knows how it ends.
                    _ => None,
                }
            }
        };
    }

    fn count(reads: &Reads, keep: &mut Keep, ticks: bool) -> Vec<Signal> {
        let bits = reads.chip.bits;
        let mask = Signal::mask(bits);
        let goes_down = reads.is_on(PinId::DOWN, false).unwrap_or(false);
        if Self::is_free(reads, keep) && ticks {
            keep.value = match reads.is_on(PinId::LOAD, false) {
                Some(true) => reads.number(PinId::FIRST, 0),
                Some(false) if goes_down => keep.value.map(|value| value.wrapping_sub(1) & mask),
                Some(false) => keep.value.map(|value| value.wrapping_add(1) & mask),
                None => None,
            };
        }
        let end = if goes_down { 0 } else { mask };
        let is_end = keep.value.map_or(Signal::unknown(1), |value| Signal::bit(value == end));
        vec![keep.value.map_or(Signal::unknown(bits), |value| Signal::of(value, bits)), is_end]
    }

    /// The ones that wait in a row, or one over the other.
    fn queue(reads: &Reads, keep: &mut Keep, ticks: bool) -> Vec<Signal> {
        let chip = reads.chip;
        let is_stack = chip.kind == ChipKind::Stack;
        if Self::is_free(reads, keep) && ticks {
            if reads.is_on(PinId::POP, false) == Some(true) && !keep.cells.is_empty() {
                let index = if is_stack { keep.cells.len() - 1 } else { 0 };
                keep.cells.remove(index);
            }
            if reads.is_on(PinId::PUSH, false) == Some(true) && keep.cells.len() < chip.ways() {
                keep.cells.push(reads.number(PinId::FIRST, 0).unwrap_or_default());
            }
        }
        let next = if is_stack { keep.cells.last() } else { keep.cells.first() };
        let [is_empty, is_full] = [0, chip.ways()].map(|count| keep.cells.len() == count);
        vec![
            Signal::of(next.copied().unwrap_or_default(), chip.bits),
            Signal::bit(is_empty),
            Signal::bit(is_full),
        ]
    }
}

/// The place that an address tells.
fn place(reads: &Reads, pin: u32) -> Option<usize> {
    usize::try_from(reads.number(pin, 0)?).ok()
}

fn cell(reads: &Reads, pin: u32, keep: &Keep) -> Option<u64> {
    keep.cells.get(place(reads, pin)?).copied()
}
