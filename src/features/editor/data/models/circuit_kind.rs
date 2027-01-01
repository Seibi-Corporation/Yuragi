/// A circuit ready to open, made only with simpler ones: from a gate of one
/// kind to a computer that runs a program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CircuitKind {
    Not,
    And,
    Or,
    Xor,
    Mux,
    Decoder,
    HalfAdder,
    FullAdder,
    Adder,
    Subtractor,
    Equal,
    Alu,
    LatchSr,
    LatchD,
    FlipD,
    Cell,
    Register,
    Registers,
    Words,
    Counter,
    ProgramCounter,
    Calls,
    Control,
    Flags,
    Sequencer,
    Addresses,
    Bus,
    Timer,
    Interrupt,
    Spi,
    Uart,
    OpenLine,
    Console,
    Video,
    Dma,
    Disk,
    Cache,
    Computer,
}

/// The branches of their tree, in the order in which a person would make them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CircuitGroup {
    Gates,
    Sums,
    Memory,
    Control,
    Devices,
    Machines,
}

impl CircuitGroup {
    pub const ALL: [Self; 6] =
        [Self::Gates, Self::Sums, Self::Memory, Self::Control, Self::Devices, Self::Machines];

    #[must_use]
    pub const fn kinds(self) -> &'static [CircuitKind] {
        use CircuitKind as Kind;
        match self {
            Self::Gates => &[Kind::Not, Kind::And, Kind::Or, Kind::Xor, Kind::Mux, Kind::Decoder],
            Self::Sums => &[
                Kind::HalfAdder,
                Kind::FullAdder,
                Kind::Adder,
                Kind::Subtractor,
                Kind::Equal,
                Kind::Alu,
            ],
            Self::Memory => &[
                Kind::LatchSr,
                Kind::LatchD,
                Kind::FlipD,
                Kind::Cell,
                Kind::Register,
                Kind::Registers,
                Kind::Words,
            ],
            Self::Control => &[
                Kind::Counter,
                Kind::ProgramCounter,
                Kind::Calls,
                Kind::Control,
                Kind::Flags,
                Kind::Sequencer,
                Kind::Addresses,
                Kind::Bus,
            ],
            Self::Devices => &[
                Kind::Timer,
                Kind::Interrupt,
                Kind::Spi,
                Kind::Uart,
                Kind::OpenLine,
                Kind::Console,
                Kind::Video,
                Kind::Dma,
                Kind::Disk,
                Kind::Cache,
            ],
            Self::Machines => &[Kind::Computer],
        }
    }
}

impl CircuitKind {
    pub fn all() -> impl Iterator<Item = Self> {
        CircuitGroup::ALL.into_iter().flat_map(CircuitGroup::kinds).copied()
    }
}
