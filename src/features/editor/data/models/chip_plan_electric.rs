//! The lines of the electric parts.

use super::chip_plan::{PinId, PinPlan, control, into, out};
use super::{Chip, ChipKind, Side};

impl Chip {
    pub(super) fn electric_plan(&self) -> Vec<PinPlan> {
        use PinId as Id;
        let at = |side, pin: PinPlan| PinPlan { side, ..pin };
        let ends = || vec![into(Id::FIRST, "", 1), out(Id::OUT, "", 1)];
        match self.kind {
            // The gate, where it comes from and where it goes.
            ChipKind::Nmos => vec![
                into(Id::FIRST, "", 1),
                at(Side::Bottom, into(Id::SECOND, "", 1)),
                at(Side::Top, out(Id::OUT, "", 1)),
            ],
            ChipKind::Pmos => vec![
                into(Id::FIRST, "", 1),
                at(Side::Top, into(Id::SECOND, "", 1)),
                at(Side::Bottom, out(Id::OUT, "", 1)),
            ],
            ChipKind::Transmission => {
                let mut pins = ends();
                pins.push(control(Id::CONTROL, "", 1));
                pins
            }
            ChipKind::Relay => vec![
                into(Id::CONTROL, "in", 1),
                into(Id::FIRST, "com", 1),
                out(Id::OUT, "no", 1),
                out(Id::OUT_B, "nc", 1),
            ],
            ChipKind::Battery => {
                vec![at(Side::Left, out(Id::OUT_B, "", 1)), out(Id::OUT, "", 1)]
            }
            _ => ends(),
        }
    }
}
