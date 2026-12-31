//! The lines of the screens, the keys and the processor.

use super::chip_plan::{PinId, PinPlan, into, out};
use super::{Chip, ChipKind};

/// The bits of a letter.
const LETTER: u8 = 8;

impl Chip {
    /// The letters of a screen: in a line, and how many lines.
    pub const LETTERS: [usize; 2] = [16, 4];
    pub const KEYS: u8 = 16;
    /// The bits that tell where a processor writes.
    pub const PORT_BITS: u8 = 4;

    pub(super) fn device_plan(&self) -> Vec<PinPlan> {
        use PinId as Id;
        let bits = self.bits;
        let clock = || into(Id::CLOCK, Self::CLOCK_NAME, 1);
        let clear = || into(Id::CLEAR, "clr", 1);
        match self.kind {
            ChipKind::Segments => vec![into(Id::FIRST, "", LETTER)],
            ChipKind::Rgb => vec![
                into(Id::FIRST, "r", bits),
                into(Id::SECOND, "g", bits),
                into(Id::CARRY, "b", bits),
            ],
            ChipKind::Matrix => vec![
                into(Id::ADDRESS, "row", self.choice),
                into(Id::FIRST, "d", bits),
                into(Id::WRITE, "we", 1),
                clock(),
                clear(),
            ],
            ChipKind::TextScreen => {
                vec![into(Id::FIRST, "d", LETTER), into(Id::WRITE, "we", 1), clock(), clear()]
            }
            ChipKind::Buzzer => vec![into(Id::FIRST, "", 1), into(Id::SECOND, "note", LETTER)],
            ChipKind::Dip => vec![out(Id::OUT, "", bits)],
            ChipKind::Keypad => {
                vec![out(Id::OUT, "", Self::PORT_BITS), out(Id::OUT_B, "", 1)]
            }
            ChipKind::Keyboard => vec![
                into(Id::POP, "pop", 1),
                clock(),
                out(Id::OUT, "q", LETTER),
                out(Id::OUT_B, "any", 1),
            ],
            ChipKind::Cpu => vec![
                into(Id::FIRST, "in", bits),
                into(Id::ENABLE, "en", 1),
                clock(),
                clear(),
                out(Id::OUT, "out", bits),
                out(Id::OUT_B, "port", Self::PORT_BITS),
                out(Id::OUT_C, "wr", 1),
                out(Id::OUT_D, "hlt", 1),
            ],
            _ => vec![into(Id::FIRST, "", bits)],
        }
    }
}
