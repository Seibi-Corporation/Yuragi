use super::super::models::{Chip, ChipKind, PinId, Signal};
use super::memory::Keep;
use super::reads::Reads;

/// The parts that are seen and touched, and the processor.
pub struct Devices;

impl Devices {
    /// What each output says. `keys` has a bit for each key that is down.
    #[must_use]
    pub fn answer(reads: &Reads, keep: &mut Keep, keys: u64) -> Vec<Signal> {
        let chip = reads.chip;
        match chip.kind {
            ChipKind::Dip => vec![Signal::of(keys, chip.bits)],
            ChipKind::Keypad => {
                // It goes on saying the last one.
                if keys != 0 {
                    keep.value = Some(u64::from(u64::BITS - 1 - keys.leading_zeros()));
                }
                let last = keep.value.unwrap_or_default();
                vec![Signal::of(last, Chip::PORT_BITS), Signal::bit(keys != 0)]
            }
            ChipKind::Keyboard => {
                if keep.ticks(reads) && Self::is_told(reads, PinId::POP) && !keep.cells.is_empty() {
                    keep.cells.remove(0);
                }
                let next = keep.cells.first().copied().unwrap_or_default();
                vec![Signal::of(next, u8::BITS as u8), Signal::bit(!keep.cells.is_empty())]
            }
            ChipKind::Matrix => {
                let ticks = keep.ticks(reads);
                if Self::is_told(reads, PinId::CLEAR) {
                    keep.cells.fill(0);
                } else if ticks {
                    keep.write(reads, PinId::ADDRESS);
                }
                Vec::new()
            }
            ChipKind::TextScreen => {
                let ticks = keep.ticks(reads);
                if Self::is_told(reads, PinId::CLEAR) {
                    keep.cells.clear();
                } else if ticks
                    && Self::is_told(reads, PinId::WRITE)
                    && let Some(letter) = reads.number(PinId::FIRST, 0)
                {
                    Self::type_letter(&mut keep.cells, letter);
                }
                Vec::new()
            }
            ChipKind::Cpu => Self::run(reads, keep),
            _ => Vec::new(),
        }
    }

    fn is_told(reads: &Reads, pin: u32) -> bool {
        reads.is_on(pin, false) == Some(true)
    }

    /// The first line leaves when there is no room for another one.
    fn type_letter(cells: &mut Vec<u64>, letter: u64) {
        match letter {
            BACK => {
                cells.pop();
            }
            0 => {}
            _ => cells.push(letter),
        }
        while Self::lines(cells).len() > Chip::LETTERS[1] {
            let [across, _] = Chip::LETTERS;
            let end = cells.iter().take(across).position(|cell| *cell == NEW_LINE);
            cells.drain(..end.map_or(across, |end| end + 1).min(cells.len()));
        }
    }

    /// The letters of a screen, line by line.
    #[must_use]
    pub fn lines(cells: &[u64]) -> Vec<String> {
        let mut lines = vec![String::new()];
        for cell in cells {
            let is_full = lines.last().is_some_and(|line| line.chars().count() == Chip::LETTERS[0]);
            if *cell == NEW_LINE || is_full {
                lines.push(String::new());
            }
            if *cell != NEW_LINE
                && let Some(line) = lines.last_mut()
            {
                line.push(u8::try_from(*cell).map_or(char::REPLACEMENT_CHARACTER, char::from));
            }
        }
        lines
    }

    fn run(reads: &Reads, keep: &mut Keep) -> Vec<Signal> {
        let chip = reads.chip;
        let ticks = keep.ticks(reads);
        let Some(processor) = &mut keep.processor else { return Vec::new() };
        if Self::is_told(reads, PinId::CLEAR) {
            processor.restart();
        } else if ticks && reads.is_on(PinId::ENABLE, true) == Some(true) {
            processor.step(reads.number(PinId::FIRST, 0));
        }
        if !processor.is_understood() {
            let unknown = Signal::unknown;
            return vec![unknown(chip.bits), unknown(Chip::PORT_BITS), unknown(1), unknown(1)];
        }
        vec![
            Signal::of(processor.out, chip.bits),
            Signal::of(processor.port, Chip::PORT_BITS),
            Signal::bit(processor.writes),
            Signal::bit(processor.is_halted),
        ]
    }
}

/// The two letters that are not seen, as every computer writes them.
pub const NEW_LINE: u64 = 10;
pub const BACK: u64 = 8;
