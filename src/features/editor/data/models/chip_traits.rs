//! What each kind of part can have.

use super::ChipKind;

impl ChipKind {
    /// It can have more than two inputs.
    #[must_use]
    pub const fn has_inputs(self) -> bool {
        matches!(
            self,
            Self::And
                | Self::Nand
                | Self::Or
                | Self::Nor
                | Self::Xor
                | Self::Xnor
                | Self::Parity
                | Self::Block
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
            && !self.is_electric()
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
                    | Self::Buzzer
                    | Self::Keyboard
                    | Self::Block
                    | Self::Own
            )
    }

    /// The ones of electricity.
    #[must_use]
    pub const fn is_electric(self) -> bool {
        matches!(
            self,
            Self::Nmos
                | Self::Pmos
                | Self::Transmission
                | Self::Relay
                | Self::Diode
                | Self::Resistor
                | Self::Capacitor
                | Self::Inductor
                | Self::Battery
        )
    }

    /// Anybody else in its line wins.
    #[must_use]
    pub const fn is_weak(self) -> bool {
        matches!(self, Self::PullUp | Self::PullDown | Self::Resistor)
    }

    /// It is there to be seen, and signals do nothing in it.
    #[must_use]
    pub const fn is_drawn_only(self) -> bool {
        matches!(self, Self::Block | Self::Capacitor)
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
            Self::Block => Some(16),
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
        (self.has_inputs() && !self.is_drawn_only()) || matches!(self, Self::Buffer | Self::Not)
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
                | Self::Relay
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
                | Self::Buzzer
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
