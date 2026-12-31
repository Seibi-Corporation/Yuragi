//! The lines of each part, with their names and how many bits they have.

use super::{Chip, ChipKind, Flow, Side};

/// The number of each pin. It is the same in all the parts that have it.
pub struct PinId;

impl PinId {
    /// The first input. The next ones follow it.
    pub const FIRST: u32 = 1;
    pub const SECOND: u32 = 2;
    /// What was carried from before.
    pub const CARRY: u32 = 3;
    pub const ENABLE: u32 = 42;
    pub const CLOCK: u32 = 43;
    pub const CLEAR: u32 = 44;
    pub const SET: u32 = 45;
    pub const RESET: u32 = 46;
    pub const LOAD: u32 = 47;
    pub const DOWN: u32 = 48;
    pub const ADDRESS: u32 = 49;
    pub const ADDRESS_B: u32 = 50;
    pub const WRITE_ADDRESS: u32 = 51;
    pub const WRITE: u32 = 52;
    pub const PUSH: u32 = 53;
    pub const POP: u32 = 54;
    /// The first output. The next ones follow it.
    pub const OUT: u32 = 101;
    pub const OUT_B: u32 = 102;
    pub const OUT_C: u32 = 103;
    pub const OUT_D: u32 = 104;
    /// What chooses, or tells what to do.
    pub const CONTROL: u32 = 201;
    pub const CONTROL_B: u32 = 202;
}

/// One line of a part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinPlan {
    pub id: u32,
    pub name: String,
    pub flow: Flow,
    pub side: Side,
    pub bits: u8,
}

/// An input on the left.
pub(super) fn into(id: u32, name: &str, bits: u8) -> PinPlan {
    PinPlan { id, name: name.to_owned(), flow: Flow::In, side: Side::Left, bits }
}

/// An output on the right.
pub(super) fn out(id: u32, name: &str, bits: u8) -> PinPlan {
    PinPlan { id, name: name.to_owned(), flow: Flow::Out, side: Side::Right, bits }
}

/// An input below.
pub(super) fn control(id: u32, name: &str, bits: u8) -> PinPlan {
    PinPlan { side: Side::Bottom, ..into(id, name, bits) }
}

/// Several in a row, with their numbers.
pub(super) fn row(count: usize, make: impl Fn(u32, &str) -> PinPlan) -> Vec<PinPlan> {
    (0..).zip(0..count).map(|(index, _): (u32, usize)| make(index, &index.to_string())).collect()
}

impl Chip {
    pub const OUT: u32 = PinId::OUT;
    pub const CONTROL: u32 = PinId::CONTROL;

    /// The bits of a bus that go to one of its parts: the first, and how many.
    #[must_use]
    pub fn portion(&self, index: u8) -> (u8, u8) {
        let edge = |index: u8| u16::from(self.bits) * u16::from(index) / u16::from(self.inputs);
        let [low, high] = [edge(index), edge(index + 1)].map(|edge| edge as u8);
        (low, high - low)
    }

    /// How many bits say how far to shift.
    pub(super) const fn shift_bits(&self) -> u8 {
        let most = self.bits - 1;
        let bits = u8::BITS - most.leading_zeros();
        if bits == 0 { 1 } else { bits as u8 }
    }

    /// All its lines, each side from top to bottom.
    #[must_use]
    pub fn plan(&self) -> Vec<PinPlan> {
        use PinId as Id;
        let (bits, choice) = (self.bits, self.choice);
        let clock = || into(Id::CLOCK, Self::CLOCK_NAME, 1);
        let clear = || into(Id::CLEAR, "clr", 1);
        let flip = |pins: Vec<PinPlan>| {
            let both = [out(Id::OUT, "q", 1), out(Id::OUT_B, "q", 1)];
            pins.into_iter().chain(both).collect()
        };
        match self.kind {
            ChipKind::Power | ChipKind::PullUp => {
                vec![PinPlan { side: Side::Bottom, ..out(Id::OUT, "", 1) }]
            }
            ChipKind::Ground | ChipKind::PullDown => {
                vec![PinPlan { side: Side::Top, ..out(Id::OUT, "", 1) }]
            }
            ChipKind::Push | ChipKind::Clock => vec![out(Id::OUT, "", 1)],
            ChipKind::Wave | ChipKind::Constant => vec![out(Id::OUT, "", bits)],
            ChipKind::Tunnel if self.is_reversed => {
                vec![PinPlan { side: Side::Right, ..into(Id::FIRST, "", bits) }]
            }
            ChipKind::Probe | ChipKind::Tunnel => vec![into(Id::FIRST, "", bits)],
            ChipKind::Buffer | ChipKind::Not => {
                vec![into(Id::FIRST, "", bits), out(Id::OUT, "", bits)]
            }
            ChipKind::Schmitt => vec![into(Id::FIRST, "", bits), out(Id::OUT, "", 1)],
            ChipKind::TriState => {
                vec![into(Id::FIRST, "", bits), out(Id::OUT, "", bits), control(Id::CONTROL, "", 1)]
            }
            ChipKind::Block => {
                let mut pins = row(self.inputs.into(), |id, _| into(id + Id::FIRST, "", 1));
                pins.extend(row(choice.into(), |id, _| out(id + Id::OUT, "", 1)));
                pins
            }
            // Its lines are the ones of its circuit.
            ChipKind::Own => Vec::new(),
            kind if kind.is_electric() => self.electric_plan(),
            kind if kind.has_inputs() => {
                let mut pins = row(self.inputs.into(), |id, _| into(id + Id::FIRST, "", bits));
                pins.push(out(Id::OUT, "", bits));
                pins
            }
            ChipKind::Splitter | ChipKind::Joiner => self.parts_of_bus(),
            ChipKind::Transceiver => vec![
                into(Id::FIRST, "a", bits),
                out(Id::OUT, "b", bits),
                control(Id::CONTROL, "dir", 1),
                control(Id::CONTROL_B, "oe", 1),
            ],
            ChipKind::Mux => {
                let mut pins = row(self.ways(), |id, name| into(id + Id::FIRST, name, bits));
                pins.extend([out(Id::OUT, "", bits), control(Id::CONTROL, "", choice)]);
                pins
            }
            ChipKind::Demux => {
                let mut pins = vec![into(Id::FIRST, "", bits), control(Id::CONTROL, "", choice)];
                pins.extend(row(self.ways(), |id, name| out(id + Id::OUT, name, bits)));
                pins
            }
            ChipKind::Decoder => {
                let mut pins = vec![into(Id::FIRST, "", choice)];
                pins.extend(row(self.ways(), |id, name| out(id + Id::OUT, name, 1)));
                pins
            }
            ChipKind::Encoder => {
                let mut pins = row(self.ways(), |id, name| into(id + Id::FIRST, name, 1));
                // Below, if any of them is on.
                let any = PinPlan { side: Side::Bottom, ..out(Id::OUT_B, "", 1) };
                pins.extend([out(Id::OUT, "", choice), any]);
                pins
            }
            ChipKind::LatchSr => flip(vec![into(Id::SET, "s", 1), into(Id::RESET, "r", 1)]),
            ChipKind::LatchD => flip(vec![into(Id::FIRST, "d", 1), into(Id::ENABLE, "en", 1)]),
            ChipKind::FlipD => flip(vec![into(Id::FIRST, "d", 1), clock(), clear()]),
            ChipKind::FlipT => flip(vec![into(Id::FIRST, "t", 1), clock(), clear()]),
            ChipKind::FlipJk => {
                flip(vec![into(Id::SET, "j", 1), clock(), into(Id::RESET, "k", 1), clear()])
            }
            ChipKind::FlipSr => {
                flip(vec![into(Id::SET, "s", 1), clock(), into(Id::RESET, "r", 1), clear()])
            }
            kind if kind.is_device() || kind == ChipKind::Cpu => self.device_plan(),
            _ if self.kind.remembers() => self.memory_plan(),
            _ => self.sums_plan(),
        }
    }

    pub const CLOCK_NAME: &str = "clk";

    fn parts_of_bus(&self) -> Vec<PinPlan> {
        let is_splitter = self.kind == ChipKind::Splitter;
        let part = |index: u8| {
            let (low, bits) = self.portion(index);
            let last = (low + bits).saturating_sub(1).to_string();
            let name = if bits > 1 { [&low.to_string(), "-", &last].concat() } else { last };
            if is_splitter {
                out(PinId::OUT + u32::from(index), &name, bits)
            } else {
                into(PinId::FIRST + u32::from(index), &name, bits)
            }
        };
        let bus = if is_splitter {
            into(PinId::FIRST, "", self.bits)
        } else {
            out(PinId::OUT, "", self.bits)
        };
        [bus].into_iter().chain((0..self.inputs).map(part)).collect()
    }
}
