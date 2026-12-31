use std::cmp::Ordering;

use super::super::models::{Chip, ChipKind, PinId, ShiftWay, Signal};
use super::reads::Reads;

/// The parts that do sums. When something is not known, neither is the answer.
pub struct Arithmetic;

impl Arithmetic {
    /// What each output says, in their order.
    #[must_use]
    pub fn answer(reads: &Reads) -> Option<Vec<u64>> {
        let chip = reads.chip;
        let bits = chip.bits;
        let a = reads.number(PinId::FIRST, 0)?;
        let b = reads.number(PinId::SECOND, 0)?;
        let carried = reads.number(PinId::CARRY, 0)?;
        let answer = match chip.kind {
            ChipKind::HalfAdder | ChipKind::FullAdder | ChipKind::Adder => {
                Self::add(a, b, carried, bits).to_vec()
            }
            ChipKind::Subtractor => Self::subtract(a, b, carried, bits).to_vec(),
            ChipKind::Multiplier => multiply(chip, a, b),
            ChipKind::Divider => divide(chip, a, b)?,
            ChipKind::Comparator => {
                let order =
                    if chip.is_signed { signed(a, bits).cmp(&signed(b, bits)) } else { a.cmp(&b) };
                [Ordering::Greater, Ordering::Equal, Ordering::Less]
                    .map(|one| u64::from(order == one))
                    .to_vec()
            }
            ChipKind::Shifter => vec![Self::shift(chip.shift, a, b, bits)],
            ChipKind::Negator => vec![a.wrapping_neg() & Signal::mask(bits)],
            ChipKind::Extender => {
                let value = if chip.is_signed { low(signed(a, bits)) } else { a };
                vec![value & Signal::mask(chip.wide)]
            }
            _ => Self::alu(reads.number(PinId::CONTROL, 0)?, a, b, bits),
        };
        Some(answer)
    }

    #[must_use]
    pub fn add(a: u64, b: u64, carried: u64, bits: u8) -> [u64; 2] {
        let sum = i128::from(a) + i128::from(b) + i128::from(carried);
        [low(sum) & Signal::mask(bits), low(sum >> bits) & 1]
    }

    #[must_use]
    pub fn subtract(a: u64, b: u64, carried: u64, bits: u8) -> [u64; 2] {
        let rest = i128::from(a) - i128::from(b) - i128::from(carried);
        [low(rest) & Signal::mask(bits), u64::from(rest < 0)]
    }

    #[must_use]
    pub fn shift(way: ShiftWay, value: u64, by: u64, bits: u8) -> u64 {
        let mask = Signal::mask(bits);
        let all = u64::from(bits);
        let is_out = by >= all;
        match way {
            ShiftWay::Left if is_out => 0,
            ShiftWay::Left => (value << by) & mask,
            ShiftWay::Right if is_out => 0,
            ShiftWay::Right => value >> by,
            ShiftWay::Signed => low(signed(value, bits) >> by.min(all)) & mask,
            ShiftWay::Around => match by % all {
                0 => value,
                by => ((value << by) | (value >> (all - by))) & mask,
            },
        }
    }

    /// Adds, takes away, AND, OR, XOR, to the left, to the right, or if it is
    /// less. Then if the answer is zero, and what is carried.
    #[must_use]
    pub fn alu(operation: u64, a: u64, b: u64, bits: u8) -> Vec<u64> {
        let (value, carried) = match operation {
            0 | 1 => {
                let both = if operation == 0 {
                    Self::add(a, b, 0, bits)
                } else {
                    Self::subtract(a, b, 0, bits)
                };
                (both[0], both[1])
            }
            2 => (a & b, 0),
            3 => (a | b, 0),
            4 => (a ^ b, 0),
            5 => (Self::shift(ShiftWay::Left, a, b, bits), 0),
            6 => (Self::shift(ShiftWay::Right, a, b, bits), 0),
            _ => (u64::from(signed(a, bits) < signed(b, bits)), 0),
        };
        vec![value, u64::from(value == 0), carried]
    }
}

fn multiply(chip: &Chip, a: u64, b: u64) -> Vec<u64> {
    let mask = Signal::mask(chip.bits);
    if chip.is_signed {
        let all = signed(a, chip.bits) * signed(b, chip.bits);
        vec![low(all) & mask, low(all >> chip.bits) & mask]
    } else {
        let all = u128::from(a) * u128::from(b);
        let part = |all: u128| (all & u128::from(mask)) as u64;
        vec![part(all), part(all >> chip.bits)]
    }
}

/// Nobody knows how many times zero fits.
fn divide(chip: &Chip, a: u64, b: u64) -> Option<Vec<u64>> {
    if b == 0 {
        return None;
    }
    if !chip.is_signed {
        return Some(vec![a / b, a % b]);
    }
    let mask = Signal::mask(chip.bits);
    let (a, b) = (signed(a, chip.bits), signed(b, chip.bits));
    Some(vec![low(a / b) & mask, low(a % b) & mask])
}

/// The same bits, when the last one says that it is under zero.
fn signed(value: u64, bits: u8) -> i128 {
    let is_under = (value >> (bits - 1)) & 1 == 1;
    i128::from(value) - if is_under { 1_i128 << bits } else { 0 }
}

/// The last 64 bits.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "only its bits")]
const fn low(value: i128) -> u64 {
    value as u64
}
