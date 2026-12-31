use egui::{Vec2, vec2};
use serde::{Deserialize, Serialize};

use super::{Flow, Pin, Side, Signal};
use crate::core::theme::{YuragiCanvas, YuragiMotion};

/// A part that works with signals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChipKind {
    /// Always on, always off, and a number.
    Power,
    Ground,
    Constant,
    /// On while it is pressed.
    Push,
    Clock,
    Wave,
    Buffer,
    Not,
    And,
    Nand,
    Or,
    Nor,
    Xor,
    Xnor,
    /// On when an odd number of its inputs are.
    Parity,
    /// Lets go of the line while its control is off.
    TriState,
    /// Changes at two different heights, so a trembling signal does not.
    Schmitt,
    PullUp,
    PullDown,
    /// The ones with the same name are the same line.
    Tunnel,
    /// Shows the number that goes through.
    Probe,
}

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
    /// Drawn as a rectangle with its sign, and not with its own shape.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_box: bool,
}

const fn two() -> u8 {
    2
}

const fn one() -> u8 {
    1
}

const fn once() -> f32 {
    1.0
}

impl ChipKind {
    pub const SOURCES: [Self; 6] =
        [Self::Push, Self::Clock, Self::Wave, Self::Constant, Self::Power, Self::Ground];
    pub const GATES: [Self; 11] = [
        Self::And,
        Self::Or,
        Self::Xor,
        Self::Not,
        Self::Nand,
        Self::Nor,
        Self::Xnor,
        Self::Buffer,
        Self::Parity,
        Self::TriState,
        Self::Schmitt,
    ];
    pub const LINES: [Self; 4] = [Self::Probe, Self::Tunnel, Self::PullUp, Self::PullDown];

    /// It can have more than two inputs.
    #[must_use]
    pub const fn has_inputs(self) -> bool {
        matches!(
            self,
            Self::And | Self::Nand | Self::Or | Self::Nor | Self::Xor | Self::Xnor | Self::Parity
        )
    }

    #[must_use]
    pub const fn has_hertz(self) -> bool {
        matches!(self, Self::Clock | Self::Wave)
    }

    /// Its lines can be a bus.
    #[must_use]
    pub const fn has_bits(self) -> bool {
        !matches!(self, Self::Power | Self::Ground | Self::Push | Self::Clock)
    }

    /// It has a shape of its own, besides the rectangle.
    #[must_use]
    pub const fn has_shape(self) -> bool {
        self.has_inputs() || matches!(self, Self::Buffer | Self::Not)
    }

    /// Its output goes through the bubble that turns it around.
    #[must_use]
    pub const fn negates(self) -> bool {
        matches!(self, Self::Not | Self::Nand | Self::Nor | Self::Xnor)
    }

    /// It answers to who presses it.
    #[must_use]
    pub const fn is_pressed(self) -> bool {
        matches!(self, Self::Push)
    }
}

impl Chip {
    pub const MOST_INPUTS: u8 = 32;
    pub const FASTEST: f32 = YuragiMotion::CLOCK_FASTEST;
    pub const SLOWEST: f32 = YuragiMotion::CLOCK_SLOWEST;
    /// The number of its first output pin, and of the one that controls it.
    pub const OUT: u32 = 101;
    pub const CONTROL: u32 = 201;

    #[must_use]
    pub const fn new(kind: ChipKind) -> Self {
        let bits = if matches!(kind, ChipKind::Wave) { 8 } else { 1 };
        Self { kind, inputs: 2, bits, hertz: 1.0, wave: WaveForm::Sine, value: 1, is_box: false }
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        (2..=Self::MOST_INPUTS).contains(&self.inputs)
            && (1..=Signal::MOST_BITS).contains(&self.bits)
            && (Self::SLOWEST..=Self::FASTEST).contains(&self.hertz)
    }

    /// How big it is. More inputs need more height.
    #[must_use]
    pub fn size(&self) -> Vec2 {
        let size: Vec2 = match self.kind {
            ChipKind::Power | ChipKind::Ground | ChipKind::PullUp | ChipKind::PullDown => {
                YuragiCanvas::CHIP_SMALL.into()
            }
            ChipKind::Push | ChipKind::Clock | ChipKind::Wave | ChipKind::Constant => {
                YuragiCanvas::CHIP_SOURCE.into()
            }
            _ => YuragiCanvas::CHIP.into(),
        };
        if !self.kind.has_inputs() {
            return size;
        }
        vec2(size.x, size.y.max(f32::from(self.inputs) * YuragiCanvas::CHIP_PIN_GAP))
    }

    /// Where its lines arrive and leave.
    #[must_use]
    pub fn pins(&self) -> Vec<Pin> {
        let pin = |id, flow, side, along| Pin { id, name: String::new(), flow, side, along };
        let output = pin(Self::OUT, Flow::Out, Side::Right, 0.5);
        let input = pin(1, Flow::In, Side::Left, 0.5);
        match self.kind {
            ChipKind::Power | ChipKind::PullUp => {
                vec![pin(Self::OUT, Flow::Out, Side::Bottom, 0.5)]
            }
            ChipKind::Ground | ChipKind::PullDown => {
                vec![pin(Self::OUT, Flow::Out, Side::Top, 0.5)]
            }
            ChipKind::Push | ChipKind::Clock | ChipKind::Wave | ChipKind::Constant => vec![output],
            ChipKind::Probe | ChipKind::Tunnel => vec![input],
            ChipKind::Buffer | ChipKind::Not | ChipKind::Schmitt => vec![input, output],
            ChipKind::TriState => {
                vec![input, output, pin(Self::CONTROL, Flow::In, Side::Bottom, 0.5)]
            }
            _ => {
                let count = f32::from(self.inputs);
                let inputs = (0..self.inputs).map(|index| {
                    let along = (f32::from(index) + 0.5) / count;
                    pin(u32::from(index) + 1, Flow::In, Side::Left, along)
                });
                inputs.chain([output]).collect()
            }
        }
    }
}
