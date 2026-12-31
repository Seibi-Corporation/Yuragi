//! The parts in the order that the panel offers them.

use super::ChipKind;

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

    pub const DEVICES: [Self; 10] = [
        Self::Digits,
        Self::Segments,
        Self::LedBar,
        Self::Rgb,
        Self::Matrix,
        Self::TextScreen,
        Self::Dip,
        Self::Keypad,
        Self::Keyboard,
        Self::Buzzer,
    ];
    pub const COMPUTER: [Self; 2] = [Self::Cpu, Self::Block];
    pub const ELECTRIC: [Self; 9] = [
        Self::Nmos,
        Self::Pmos,
        Self::Transmission,
        Self::Relay,
        Self::Diode,
        Self::Resistor,
        Self::Capacitor,
        Self::Inductor,
        Self::Battery,
    ];

    /// The ones that anybody can add. The ones of a person are apart.
    pub fn all() -> impl Iterator<Item = Self> {
        let first = Self::GATES.into_iter().chain(Self::SOURCES).chain(Self::LINES);
        first
            .chain(Self::CHOOSERS)
            .chain(Self::ARITHMETIC)
            .chain(Self::FLIPS)
            .chain(Self::MEMORY)
            .chain(Self::DEVICES)
            .chain(Self::COMPUTER)
            .chain(Self::ELECTRIC)
    }
}
