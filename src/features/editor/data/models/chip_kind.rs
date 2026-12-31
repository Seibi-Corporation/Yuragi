use serde::{Deserialize, Serialize};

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
    /// A bus in parts, and the other way around.
    Splitter,
    Joiner,
    /// Joins two lines in the direction it is told.
    Transceiver,
    /// Takes one of several to its output, and the other way around.
    Mux,
    Demux,
    /// A number to the line with that number, and the other way around.
    Decoder,
    Encoder,
    HalfAdder,
    FullAdder,
    Adder,
    Subtractor,
    Multiplier,
    Divider,
    Comparator,
    Shifter,
    Negator,
    Extender,
    /// The part of a processor that does the sums.
    Alu,
    LatchSr,
    LatchD,
    FlipD,
    FlipT,
    FlipJk,
    FlipSr,
    Register,
    ShiftRegister,
    Counter,
    Bank,
    Ram,
    Rom,
    /// The first that came is the first that leaves.
    Fifo,
    /// The last that came is the first that leaves.
    Stack,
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
    pub const LINES: [Self; 7] = [
        Self::Probe,
        Self::Tunnel,
        Self::Splitter,
        Self::Joiner,
        Self::Transceiver,
        Self::PullUp,
        Self::PullDown,
    ];
    pub const CHOOSERS: [Self; 4] = [Self::Mux, Self::Demux, Self::Decoder, Self::Encoder];
    pub const ARITHMETIC: [Self; 11] = [
        Self::HalfAdder,
        Self::FullAdder,
        Self::Adder,
        Self::Subtractor,
        Self::Multiplier,
        Self::Divider,
        Self::Comparator,
        Self::Shifter,
        Self::Negator,
        Self::Extender,
        Self::Alu,
    ];
    /// One bit, and its opposite.
    pub const FLIPS: [Self; 6] =
        [Self::FlipD, Self::FlipT, Self::FlipJk, Self::FlipSr, Self::LatchD, Self::LatchSr];
    pub const MEMORY: [Self; 8] = [
        Self::Register,
        Self::ShiftRegister,
        Self::Counter,
        Self::Bank,
        Self::Ram,
        Self::Rom,
        Self::Fifo,
        Self::Stack,
    ];

    pub fn all() -> impl Iterator<Item = Self> {
        let first = Self::GATES.into_iter().chain(Self::SOURCES).chain(Self::LINES);
        first.chain(Self::CHOOSERS).chain(Self::ARITHMETIC).chain(Self::FLIPS).chain(Self::MEMORY)
    }

    /// It can have more than two inputs.
    #[must_use]
    pub const fn has_inputs(self) -> bool {
        matches!(
            self,
            Self::And | Self::Nand | Self::Or | Self::Nor | Self::Xor | Self::Xnor | Self::Parity
        )
    }

    /// It has a bus and the parts of it.
    #[must_use]
    pub const fn has_parts(self) -> bool {
        matches!(self, Self::Splitter | Self::Joiner)
    }

    #[must_use]
    pub const fn has_hertz(self) -> bool {
        matches!(self, Self::Clock | Self::Wave)
    }

    /// Its lines can be a bus.
    #[must_use]
    pub const fn has_bits(self) -> bool {
        !self.is_flip()
            && !matches!(
                self,
                Self::Power
                    | Self::Ground
                    | Self::Push
                    | Self::Clock
                    | Self::Decoder
                    | Self::Encoder
                    | Self::HalfAdder
                    | Self::FullAdder
            )
    }

    /// How many bits the line that chooses can have, or nothing when it has no
    /// such line.
    #[must_use]
    pub const fn most_choice(self) -> Option<u8> {
        match self {
            Self::Mux | Self::Demux | Self::Decoder | Self::Encoder => Some(5),
            Self::Bank => Some(8),
            Self::Ram | Self::Rom | Self::Fifo | Self::Stack => Some(16),
            _ => None,
        }
    }

    /// Its numbers can go under zero.
    #[must_use]
    pub const fn has_sign(self) -> bool {
        matches!(self, Self::Multiplier | Self::Divider | Self::Comparator | Self::Extender)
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

    /// It remembers one bit, and also says the opposite.
    #[must_use]
    pub const fn is_flip(self) -> bool {
        matches!(
            self,
            Self::LatchSr | Self::LatchD | Self::FlipD | Self::FlipT | Self::FlipJk | Self::FlipSr
        )
    }

    /// A rectangle with its sign above, and the name of each line inside.
    #[must_use]
    pub const fn is_card(self) -> bool {
        matches!(
            self,
            Self::HalfAdder
                | Self::FullAdder
                | Self::Adder
                | Self::Subtractor
                | Self::Multiplier
                | Self::Divider
                | Self::Comparator
                | Self::Shifter
                | Self::Negator
                | Self::Extender
                | Self::Register
                | Self::ShiftRegister
                | Self::Counter
                | Self::Bank
                | Self::Ram
                | Self::Rom
                | Self::Fifo
                | Self::Stack
        )
    }

    /// It gets narrow to one side.
    #[must_use]
    pub const fn is_chooser(self) -> bool {
        matches!(self, Self::Mux | Self::Demux | Self::Decoder | Self::Encoder)
    }

    /// A person can write what it has.
    #[must_use]
    pub const fn has_cells(self) -> bool {
        matches!(self, Self::Ram | Self::Rom)
    }

    /// It keeps something from one moment to another.
    #[must_use]
    pub const fn remembers(self) -> bool {
        self.is_flip()
            || matches!(
                self,
                Self::Register
                    | Self::ShiftRegister
                    | Self::Counter
                    | Self::Bank
                    | Self::Ram
                    | Self::Rom
                    | Self::Fifo
                    | Self::Stack
            )
    }
}
