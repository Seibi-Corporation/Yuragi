//! The clocks of a circuit.

use super::super::models::{ChipKind, ObjectId};
use super::circuit::Circuit;
use crate::core::theme::YuragiMotion;

impl Circuit {
    /// The clocks and the waves go to a moment, in seconds.
    pub fn go_to(&mut self, now: f64) {
        self.now = now;
        let parts = self.parts.iter().enumerate();
        self.awake
            .extend(parts.filter(|(_, part)| part.chip.kind.has_hertz()).map(|(index, _)| index));
    }

    /// How long until a clock changes. `None` when there is none.
    #[must_use]
    pub fn rests(&self) -> Option<f64> {
        if self.is_restless() {
            return Some(0.0);
        }
        let waits = self.parts.iter().filter_map(|part| {
            let hertz = f64::from(part.chip.hertz);
            match part.chip.kind {
                ChipKind::Clock => {
                    let half = 0.5 / hertz;
                    Some(half - self.now.rem_euclid(half))
                }
                ChipKind::Wave => Some(YuragiMotion::WAVE_LOOKS.recip()),
                _ => None,
            }
        });
        waits.min_by(f64::total_cmp)
    }

    /// The moment when the next clock goes up or down.
    #[must_use]
    pub fn next_edge(&self) -> Option<f64> {
        let edges = self.parts.iter().filter(|part| part.chip.kind == ChipKind::Clock);
        let edges = edges.map(|part| {
            let half = 0.5 / f64::from(part.chip.hertz);
            ((self.now / half).floor() + 1.0 + YuragiMotion::CLOCK_SURE) * half
        });
        edges.min_by(f64::total_cmp)
    }

    /// Something in it goes with the time.
    #[must_use]
    pub fn has_time(&self) -> bool {
        self.parts.iter().any(|part| part.chip.kind.has_hertz())
    }

    #[must_use]
    pub const fn now(&self) -> f64 {
        self.now
    }

    /// The parts out of the circuit that a person turns on and off.
    pub fn outside(&self) -> impl Iterator<Item = ObjectId> {
        self.outside.keys().copied()
    }

    /// The ones that show a line.
    pub fn shown(&self) -> impl Iterator<Item = ObjectId> {
        self.shown.iter().map(|(id, _)| *id)
    }

    /// Some part keeps something from before.
    #[must_use]
    pub fn remembers(&self) -> bool {
        self.parts.iter().any(|part| part.chip.kind.remembers())
    }
}
