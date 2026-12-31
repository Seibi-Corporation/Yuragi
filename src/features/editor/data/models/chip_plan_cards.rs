//! The lines of the parts that do sums, and of the ones that remember.

use super::chip_plan::{PinId, PinPlan, control, into, out};
use super::{Chip, ChipKind};

impl Chip {
    pub(super) fn sums_plan(&self) -> Vec<PinPlan> {
        use PinId as Id;
        let bits = self.bits;
        let a = into(Id::FIRST, "a", bits);
        let b = into(Id::SECOND, "b", bits);
        match self.kind {
            ChipKind::HalfAdder => vec![a, b, out(Id::OUT, "s", 1), out(Id::OUT_B, "c", 1)],
            ChipKind::FullAdder | ChipKind::Adder | ChipKind::Subtractor => vec![
                a,
                b,
                into(Id::CARRY, "ci", 1),
                out(Id::OUT, "s", bits),
                out(Id::OUT_B, "co", 1),
            ],
            ChipKind::Multiplier => {
                vec![a, b, out(Id::OUT, "lo", bits), out(Id::OUT_B, "hi", bits)]
            }
            ChipKind::Divider => vec![a, b, out(Id::OUT, "q", bits), out(Id::OUT_B, "r", bits)],
            ChipKind::Comparator => {
                vec![a, b, out(Id::OUT, "gt", 1), out(Id::OUT_B, "eq", 1), out(Id::OUT_C, "lt", 1)]
            }
            ChipKind::Shifter => {
                vec![a, into(Id::SECOND, "n", self.shift_bits()), out(Id::OUT, "", bits)]
            }
            ChipKind::Negator => vec![into(Id::FIRST, "", bits), out(Id::OUT, "", bits)],
            ChipKind::Extender => {
                let [from, to] = [bits, self.wide].map(|bits| bits.to_string());
                vec![into(Id::FIRST, &from, bits), out(Id::OUT, &to, self.wide)]
            }
            _ => vec![
                a,
                b,
                out(Id::OUT, "s", bits),
                out(Id::OUT_B, "z", 1),
                out(Id::OUT_C, "c", 1),
                control(Id::CONTROL, "op", 3),
            ],
        }
    }

    pub(super) fn memory_plan(&self) -> Vec<PinPlan> {
        use PinId as Id;
        let (bits, choice) = (self.bits, self.choice);
        let data = into(Id::FIRST, "d", bits);
        let clock = into(Id::CLOCK, Self::CLOCK_NAME, 1);
        let clear = into(Id::CLEAR, "clr", 1);
        let enable = into(Id::ENABLE, "en", 1);
        let output = out(Id::OUT, "q", bits);
        match self.kind {
            ChipKind::Register => vec![data, enable, clock, clear, output],
            ChipKind::ShiftRegister => {
                let first = into(Id::FIRST, "d", 1);
                vec![first, enable, clock, clear, output, out(Id::OUT_B, "out", 1)]
            }
            ChipKind::Counter => vec![
                data,
                into(Id::LOAD, "ld", 1),
                into(Id::DOWN, "dn", 1),
                enable,
                clock,
                clear,
                output,
                out(Id::OUT_B, "end", 1),
            ],
            ChipKind::Bank => vec![
                into(Id::WRITE_ADDRESS, "wa", choice),
                data,
                into(Id::WRITE, "we", 1),
                clock,
                into(Id::ADDRESS, "ra", choice),
                into(Id::ADDRESS_B, "rb", choice),
                out(Id::OUT, "a", bits),
                out(Id::OUT_B, "b", bits),
            ],
            ChipKind::Ram => {
                let write = into(Id::WRITE, "we", 1);
                vec![into(Id::ADDRESS, "addr", choice), data, write, clock, output]
            }
            ChipKind::Rom => vec![into(Id::ADDRESS, "addr", choice), output],
            _ => vec![
                data,
                into(Id::PUSH, "push", 1),
                into(Id::POP, "pop", 1),
                clock,
                clear,
                output,
                out(Id::OUT_B, "empty", 1),
                out(Id::OUT_C, "full", 1),
            ],
        }
    }
}
