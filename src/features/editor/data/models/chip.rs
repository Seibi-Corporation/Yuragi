use serde::{Deserialize, Serialize};

use super::{ChipKind, PinId, Signal};
use crate::core::theme::YuragiMotion;

/// The way a wave goes up and down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaveForm {
    #[default]
    Sine,
    Square,
    Triangle,
    Saw,
}

impl WaveForm {
    pub const ALL: [Self; 4] = [Self::Sine, Self::Square, Self::Triangle, Self::Saw];

    /// Its height, from 0 to 1, at a part of its way from 0 to 1.
    #[must_use]
    pub fn height(self, along: f64) -> f64 {
        match self {
            Self::Sine => 0.5 - 0.5 * (along * std::f64::consts::TAU).cos(),
            Self::Square => f64::from(u8::from(along < 0.5)),
            Self::Triangle => 1.0 - (2.0 * along - 1.0).abs(),
            Self::Saw => along,
        }
    }
}

/// Where a shifter takes the bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShiftWay {
    #[default]
    Left,
    Right,
    /// To the right, and the sign stays.
    Signed,
    /// To the left, and what leaves comes back on the other side.
    Around,
}

impl ShiftWay {
    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Signed, Self::Around];
}

/// A part with what a person can set in it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Chip {
    pub kind: ChipKind,
    /// How many inputs, in the ones that can have several.
    #[serde(default = "two")]
    pub inputs: u8,
    /// How many bits go together in each line.
    #[serde(default = "one")]
    pub bits: u8,
    /// How many times a second.
    #[serde(default = "once")]
    pub hertz: f32,
    #[serde(default)]
    pub wave: WaveForm,
    #[serde(default)]
    pub value: u64,
    /// How many bits the line that chooses has, or the one of an address.
    #[serde(default = "one")]
    pub choice: u8,
    /// How many bits leave an extender.
    #[serde(default = "sixteen")]
    pub wide: u8,
    #[serde(default)]
    pub shift: ShiftWay,
    /// Its numbers can go under zero.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_signed: bool,
    /// Its line is on the other side.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_reversed: bool,
    /// Drawn as a rectangle with its sign, and not with its own shape.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_box: bool,
    /// The program of a processor is in the easy language, and not in orders.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_easy: bool,
}

const fn two() -> u8 {
    2
}

const fn one() -> u8 {
    1
}

const fn sixteen() -> u8 {
    16
}

const fn once() -> f32 {
    1.0
}

impl Chip {
    pub const MOST_INPUTS: u8 = 32;
    /// The words of the largest memory.
    pub const MOST_CELLS: usize = 1 << 16;
    /// The A that orchestras tune with, and what a person can hear.
    pub const TONE: u64 = 440;
    pub const TONES: [f32; 2] = YuragiMotion::TONES;
    pub const FASTEST: f32 = YuragiMotion::CLOCK_FASTEST;
    pub const SLOWEST: f32 = YuragiMotion::CLOCK_SLOWEST;

    #[must_use]
    pub const fn new(kind: ChipKind) -> Self {
        let bits = match kind {
            ChipKind::Splitter | ChipKind::Joiner => 4,
            ChipKind::Wave | ChipKind::Transceiver => 8,
            _ if kind.is_device() && kind.has_bits() => 8,
            _ if kind.has_bits() && (kind.is_card() || matches!(kind, ChipKind::Alu)) => 8,
            _ => 1,
        };
        let choice = match kind {
            ChipKind::Ram | ChipKind::Rom | ChipKind::Fifo | ChipKind::Stack => 4,
            ChipKind::Decoder | ChipKind::Encoder | ChipKind::Bank | ChipKind::Block => 2,
            ChipKind::Matrix => 3,
            _ => 1,
        };
        Self {
            kind,
            inputs: if kind.has_parts() { 4 } else { 2 },
            bits,
            hertz: 1.0,
            wave: if matches!(kind, ChipKind::Buzzer) {
                WaveForm::Triangle
            } else {
                WaveForm::Sine
            },
            value: if matches!(kind, ChipKind::Buzzer) { Self::TONE } else { 1 },
            choice,
            wide: 16,
            shift: ShiftWay::Left,
            is_signed: false,
            is_reversed: false,
            is_box: false,
            is_easy: false,
        }
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        (2..=Self::MOST_INPUTS).contains(&self.inputs)
            && (1..=self.kind.most_bits()).contains(&self.bits)
            && (1..=Signal::MOST_BITS).contains(&self.wide)
            && (1..=self.kind.most_choice().unwrap_or(u8::MAX)).contains(&self.choice)
            && (!self.kind.has_parts() || self.bits >= self.inputs)
            && (Self::SLOWEST..=Self::FASTEST).contains(&self.hertz)
    }

    /// This output goes through a bubble: it says the opposite.
    #[must_use]
    pub const fn is_turned(&self, pin: u32) -> bool {
        (self.kind.negates() && pin == PinId::OUT) || (self.kind.is_flip() && pin == PinId::OUT_B)
    }

    /// How many lines or words the one that chooses can tell apart.
    #[must_use]
    pub const fn ways(&self) -> usize {
        1 << self.choice
    }
}
