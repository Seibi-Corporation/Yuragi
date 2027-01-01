use super::super::super::super::data::models::{ChipKind, Reading, ShiftWay, WaveForm};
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
        ChipKind::Splitter => texts.chips_splitter,
        ChipKind::Joiner => texts.chips_joiner,
        ChipKind::Transceiver => texts.chips_transceiver,
        ChipKind::Mux => texts.chips_mux,
        ChipKind::Demux => texts.chips_demux,
        ChipKind::Decoder => texts.chips_decoder,
        ChipKind::Encoder => texts.chips_encoder,
        ChipKind::HalfAdder => texts.chips_half_adder,
        ChipKind::FullAdder => texts.chips_full_adder,
        ChipKind::Adder => texts.chips_adder,
        ChipKind::Subtractor => texts.chips_subtractor,
        ChipKind::Multiplier => texts.chips_multiplier,
        ChipKind::Divider => texts.chips_divider,
        ChipKind::Comparator => texts.chips_comparator,
        ChipKind::Shifter => texts.chips_shifter,
        ChipKind::Negator => texts.chips_negator,
        ChipKind::Extender => texts.chips_extender,
        ChipKind::Alu => texts.chips_alu,
        ChipKind::LatchSr => texts.chips_latch_sr,
        ChipKind::LatchD => texts.chips_latch_d,
        ChipKind::FlipD => texts.chips_flip_d,
        ChipKind::FlipT => texts.chips_flip_t,
        ChipKind::FlipJk => texts.chips_flip_jk,
        ChipKind::FlipSr => texts.chips_flip_sr,
        ChipKind::Register => texts.chips_register,
        ChipKind::ShiftRegister => texts.chips_shift_register,
        ChipKind::Counter => texts.chips_counter,
        ChipKind::Bank => texts.chips_bank,
        ChipKind::Ram => texts.chips_ram,
        ChipKind::Rom => texts.chips_rom,
        ChipKind::Fifo => texts.chips_fifo,
        ChipKind::Stack => texts.chips_stack,
        ChipKind::Segments => texts.chips_segments,
        ChipKind::Digits => texts.chips_digits,
        ChipKind::LedBar => texts.chips_led_bar,
        ChipKind::Rgb => texts.chips_rgb,
        ChipKind::Buzzer => texts.chips_buzzer,
        ChipKind::Matrix => texts.chips_matrix,
        ChipKind::TextScreen => texts.chips_text_screen,
        ChipKind::Dip => texts.chips_dip,
        ChipKind::Keypad => texts.chips_keypad,
        ChipKind::Keyboard => texts.chips_keyboard,
        ChipKind::Cpu => texts.chips_cpu,
        ChipKind::Nmos => texts.chips_nmos,
        ChipKind::Pmos => texts.chips_pmos,
        ChipKind::Transmission => texts.chips_transmission,
        ChipKind::Relay => texts.chips_relay,
        ChipKind::Diode => texts.chips_diode,
        ChipKind::Resistor => texts.chips_resistor,
        ChipKind::Capacitor => texts.chips_capacitor,
        ChipKind::Inductor => texts.chips_inductor,
        ChipKind::Battery => texts.chips_battery,
        ChipKind::Block => texts.chips_block,
        ChipKind::Own => texts.chips_own,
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

pub const fn shift_name(way: ShiftWay, texts: &YuragiTexts) -> &'static str {
    match way {
        ShiftWay::Left => texts.chips_shift_left,
        ShiftWay::Right => texts.chips_shift_right,
        ShiftWay::Signed => texts.chips_shift_signed,
        ShiftWay::Around => texts.chips_shift_around,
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
pub fn letters(value: u64, bits: u8) -> String {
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
