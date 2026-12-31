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
    /// Seven lights and a dot, one for each bit.
    Segments,
    /// A number, with one digit for each four bits.
    Digits,
    LedBar,
    Rgb,
    /// Lights in rows, that are written row by row.
    Matrix,
    /// Letters, one after another.
    TextScreen,
    /// Several small switches together.
    Dip,
    /// Sixteen keys, from 0 to F.
    Keypad,
    /// What is typed waits until somebody takes it.
    Keyboard,
    /// Follows a program.
    Cpu,
}

impl ChipKind {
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
                    | Self::Segments
                    | Self::TextScreen
                    | Self::Keypad
                    | Self::Keyboard
            )
    }

    /// How many bits its lines can have.
    #[must_use]
    pub const fn most_bits(self) -> u8 {
        match self {
            Self::LedBar | Self::Matrix | Self::Dip => 16,
            Self::Rgb => 8,
            Self::Cpu => 32,
            _ => 64,
        }
    }

    /// How many bits the line that chooses can have, or nothing when it has no
    /// such line.
    #[must_use]
    pub const fn most_choice(self) -> Option<u8> {
        match self {
            Self::Mux | Self::Demux | Self::Decoder | Self::Encoder => Some(5),
            Self::Matrix => Some(4),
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
                | Self::Cpu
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

    /// It is there to be seen or touched, more than to answer.
    #[must_use]
    pub const fn is_device(self) -> bool {
        matches!(
            self,
            Self::Digits
                | Self::Segments
                | Self::LedBar
                | Self::Rgb
                | Self::Matrix
                | Self::TextScreen
                | Self::Dip
                | Self::Keypad
                | Self::Keyboard
        )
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
                    | Self::Matrix
                    | Self::TextScreen
                    | Self::Keypad
                    | Self::Keyboard
                    | Self::Cpu
            )
    }
}
