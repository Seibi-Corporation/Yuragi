use super::super::super::data::models::{ChipKind, Reading, WaveForm};
use crate::core::l10n::YuragiTexts;

pub const fn chip_name(kind: ChipKind, texts: &YuragiTexts) -> &'static str {
    match kind {
        ChipKind::Power => texts.chips_power,
        ChipKind::Ground => texts.chips_ground,
        ChipKind::Constant => texts.chips_constant,
        ChipKind::Push => texts.chips_push,
        ChipKind::Clock => texts.chips_clock,
        ChipKind::Wave => texts.chips_wave,
        ChipKind::Buffer => texts.chips_buffer,
        ChipKind::Not => texts.chips_not,
        ChipKind::And => texts.chips_and,
        ChipKind::Nand => texts.chips_nand,
        ChipKind::Or => texts.chips_or,
        ChipKind::Nor => texts.chips_nor,
        ChipKind::Xor => texts.chips_xor,
        ChipKind::Xnor => texts.chips_xnor,
        ChipKind::Parity => texts.chips_parity,
        ChipKind::TriState => texts.chips_tri_state,
        ChipKind::Schmitt => texts.chips_schmitt,
        ChipKind::PullUp => texts.chips_pull_up,
        ChipKind::PullDown => texts.chips_pull_down,
        ChipKind::Tunnel => texts.chips_tunnel,
        ChipKind::Probe => texts.chips_probe,
    }
}

pub const fn wave_name(wave: WaveForm, texts: &YuragiTexts) -> &'static str {
    match wave {
        WaveForm::Sine => texts.chips_sine,
        WaveForm::Square => texts.chips_square,
        WaveForm::Triangle => texts.chips_triangle,
        WaveForm::Saw => texts.chips_saw,
    }
}

/// What a line says, as short as it can be painted. A large number is easier
/// to read by its bits, four in each letter.
pub fn short_reading(reading: Reading, bits: u8) -> String {
    match reading {
        Reading::Value(value) if bits > u8::BITS as u8 => letters(value, bits),
        Reading::Value(value) => value.to_string(),
        Reading::Loose => LOOSE.to_owned(),
        Reading::Fight => FIGHT.to_owned(),
    }
}

/// Four bits in each letter, with the zeros on the left.
fn letters(value: u64, bits: u8) -> String {
    let places = (0..bits.div_ceil(4)).rev();
    let digits = places.map(|place| (value >> (place * 4)) & 15);
    let letter = |digit| u32::try_from(digit).ok().and_then(|digit| char::from_digit(digit, 16));
    digits.filter_map(letter).collect::<String>().to_uppercase()
}

/// The same in words, for who hears it.
pub fn spoken_reading(reading: Reading, texts: &YuragiTexts) -> String {
    match reading {
        Reading::Value(value) => value.to_string(),
        Reading::Loose => texts.chips_loose.to_owned(),
        Reading::Fight => texts.chips_fight.to_owned(),
    }
}

/// The letters that every book uses.
const LOOSE: &str = "z";
const FIGHT: &str = "x";
