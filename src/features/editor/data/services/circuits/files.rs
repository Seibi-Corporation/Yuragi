use super::super::super::models::CircuitKind;

macro_rules! sheet {
    ($name:literal) => {
        ($name, include_str!(concat!("../../../../../../assets/circuits/", $name, ".txt")))
    };
}

/// The name of each circuit in the sheets of the others, and its own sheet.
pub const fn of(kind: CircuitKind) -> (&'static str, &'static str) {
    match kind {
        CircuitKind::Not => sheet!("not"),
        CircuitKind::And => sheet!("and"),
        CircuitKind::Or => sheet!("or"),
        CircuitKind::Xor => sheet!("xor"),
        CircuitKind::Mux => sheet!("mux"),
        CircuitKind::Decoder => sheet!("decoder"),
        CircuitKind::HalfAdder => sheet!("half_adder"),
        CircuitKind::FullAdder => sheet!("full_adder"),
        CircuitKind::Adder => sheet!("adder"),
        CircuitKind::Subtractor => sheet!("subtractor"),
        CircuitKind::Equal => sheet!("equal"),
        CircuitKind::Alu => sheet!("alu"),
        CircuitKind::LatchSr => sheet!("latch_sr"),
        CircuitKind::LatchD => sheet!("latch_d"),
        CircuitKind::FlipD => sheet!("flip_d"),
        CircuitKind::Cell => sheet!("cell"),
        CircuitKind::Register => sheet!("register"),
        CircuitKind::Registers => sheet!("registers"),
        CircuitKind::Words => sheet!("words"),
        CircuitKind::Counter => sheet!("counter"),
        CircuitKind::ProgramCounter => sheet!("program_counter"),
        CircuitKind::Control => sheet!("control"),
        CircuitKind::Flags => sheet!("flags"),
        CircuitKind::Sequencer => sheet!("sequencer"),
        CircuitKind::Addresses => sheet!("addresses"),
        CircuitKind::Bus => sheet!("bus"),
        CircuitKind::Timer => sheet!("timer"),
        CircuitKind::Interrupt => sheet!("interrupt"),
        CircuitKind::Spi => sheet!("spi"),
        CircuitKind::Uart => sheet!("uart"),
        CircuitKind::OpenLine => sheet!("open_line"),
        CircuitKind::Console => sheet!("console"),
        CircuitKind::Video => sheet!("video"),
        CircuitKind::Calls => sheet!("calls"),
        CircuitKind::Disk => sheet!("disk"),
        CircuitKind::Dma => sheet!("dma"),
        CircuitKind::Cache => sheet!("cache"),
        CircuitKind::Computer => sheet!("computer"),
    }
}
