use super::super::super::super::data::models::{CircuitGroup, CircuitKind};
use crate::core::l10n::YuragiTexts;

pub const fn circuit_group_name(group: CircuitGroup, texts: &YuragiTexts) -> &'static str {
    match group {
        CircuitGroup::Gates => texts.circuits_group_gates,
        CircuitGroup::Sums => texts.circuits_group_sums,
        CircuitGroup::Memory => texts.circuits_group_memory,
        CircuitGroup::Control => texts.circuits_group_control,
        CircuitGroup::Devices => texts.circuits_group_devices,
        CircuitGroup::Machines => texts.circuits_group_machines,
    }
}

pub const fn circuit_name(kind: CircuitKind, texts: &YuragiTexts) -> &'static str {
    match kind {
        CircuitKind::Not => texts.circuits_kind_not,
        CircuitKind::And => texts.circuits_kind_and,
        CircuitKind::Or => texts.circuits_kind_or,
        CircuitKind::Xor => texts.circuits_kind_xor,
        CircuitKind::Mux => texts.circuits_kind_mux,
        CircuitKind::Decoder => texts.circuits_kind_decoder,
        CircuitKind::HalfAdder => texts.circuits_kind_half_adder,
        CircuitKind::FullAdder => texts.circuits_kind_full_adder,
        CircuitKind::Adder => texts.circuits_kind_adder,
        CircuitKind::Subtractor => texts.circuits_kind_subtractor,
        CircuitKind::Equal => texts.circuits_kind_equal,
        CircuitKind::Alu => texts.circuits_kind_alu,
        CircuitKind::LatchSr => texts.circuits_kind_latch_sr,
        CircuitKind::LatchD => texts.circuits_kind_latch_d,
        CircuitKind::FlipD => texts.circuits_kind_flip_d,
        CircuitKind::Cell => texts.circuits_kind_cell,
        CircuitKind::Register => texts.circuits_kind_register,
        CircuitKind::Registers => texts.circuits_kind_registers,
        CircuitKind::Words => texts.circuits_kind_words,
        CircuitKind::Counter => texts.circuits_kind_counter,
        CircuitKind::ProgramCounter => texts.circuits_kind_program_counter,
        CircuitKind::Control => texts.circuits_kind_control,
        CircuitKind::Flags => texts.circuits_kind_flags,
        CircuitKind::Sequencer => texts.circuits_kind_sequencer,
        CircuitKind::Addresses => texts.circuits_kind_addresses,
        CircuitKind::Bus => texts.circuits_kind_bus,
        CircuitKind::Timer => texts.circuits_kind_timer,
        CircuitKind::Interrupt => texts.circuits_kind_interrupt,
        CircuitKind::Spi => texts.circuits_kind_spi,
        CircuitKind::Uart => texts.circuits_kind_uart,
        CircuitKind::OpenLine => texts.circuits_kind_open_line,
        CircuitKind::Console => texts.circuits_kind_console,
        CircuitKind::Video => texts.circuits_kind_video,
        CircuitKind::Calls => texts.circuits_kind_calls,
        CircuitKind::Disk => texts.circuits_kind_disk,
        CircuitKind::Dma => texts.circuits_kind_dma,
        CircuitKind::Cache => texts.circuits_kind_cache,
        CircuitKind::Computer => texts.circuits_kind_computer,
    }
}
