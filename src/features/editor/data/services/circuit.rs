use std::collections::{BTreeSet, HashMap};

use super::super::models::{Chip, ChipKind, ObjectId, Signal};
use super::Logic;
use crate::core::theme::YuragiMotion;

/// How many turns a change can take at once. A ring that never rests goes on in
/// the next frame, so it is seen and does not stop the window.
const MOST_TURNS: u32 = 1000;
/// The number of a line in the list.
pub type Line = usize;

/// A part and the lines it touches.
#[derive(Debug, Clone, PartialEq)]
pub struct CircuitPart {
    pub id: ObjectId,
    pub chip: Chip,
    /// By the order of its pins. `None` is a pin that is not joined.
    pub inputs: Vec<Option<Line>>,
    pub control: Option<Line>,
    pub output: Option<Line>,
    /// What it says now.
    pub says: Signal,
}

/// All the lines and parts of a diagram, working. Every part takes one turn to
/// answer, so what goes around keeps its order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Circuit {
    pub(super) lines: Vec<Signal>,
    /// How many bits each line has.
    pub(super) widths: Vec<u8>,
    /// How many pins and shapes each one joins.
    pub(super) joined: Vec<usize>,
    /// What resistors say, for when nobody else does.
    pub(super) pulls: Vec<Signal>,
    pub(super) parts: Vec<CircuitPart>,
    /// The parts that write in each line, and the ones that read it.
    pub(super) writers: Vec<Vec<usize>>,
    pub(super) readers: Vec<Vec<usize>>,
    /// What comes from outside: the switches and the sliders.
    pub(super) outside: HashMap<ObjectId, (Line, Signal)>,
    /// The parts out of the circuit that show a line.
    pub(super) shown: Vec<(ObjectId, Line)>,
    pub(super) pins: HashMap<(ObjectId, Option<u32>), Line>,
    pub(super) pressed: BTreeSet<ObjectId>,
    /// The parts that have to answer.
    pub(super) awake: BTreeSet<usize>,
    pub(super) now: f64,
}

impl Circuit {
    /// What goes through a pin, and how many bits it has.
    #[must_use]
    pub fn at(&self, id: ObjectId, pin: Option<u32>) -> Option<(Signal, u8)> {
        let line = *self.pins.get(&(id, pin))?;
        Some((self.lines[line], self.widths[line]))
    }

    /// What a part says.
    #[must_use]
    pub fn says(&self, id: ObjectId) -> Option<Signal> {
        self.parts.iter().find(|part| part.id == id).map(|part| part.says)
    }

    #[must_use]
    pub fn is_pressed(&self, id: ObjectId) -> bool {
        self.pressed.contains(&id)
    }

    /// It is still changing.
    #[must_use]
    pub fn is_restless(&self) -> bool {
        !self.awake.is_empty()
    }

    /// A button that is held, or let go.
    pub fn press(&mut self, id: ObjectId, is_down: bool) {
        let changed = if is_down { self.pressed.insert(id) } else { self.pressed.remove(&id) };
        if changed {
            let parts = self.parts.iter().enumerate();
            self.awake.extend(parts.filter(|(_, part)| part.id == id).map(|(index, _)| index));
        }
    }

    /// The level of a switch or of a slider, from 0 to 1.
    pub fn set_outside(&mut self, id: ObjectId, level: f64) {
        let Some((line, said)) = self.outside.get_mut(&id) else { return };
        let line = *line;
        let bits = self.widths[line];
        let new = Signal::of(portion(level, bits), bits);
        if *said != new {
            *said = new;
            self.hear(line);
        }
    }

    /// The parts out of the circuit, and their level from 0 to 1.
    #[must_use]
    pub fn levels(&self) -> Vec<(ObjectId, f64)> {
        let shown = self.shown.iter().map(|(id, line)| {
            let bits = self.widths[*line];
            let value = self.lines[*line].value(bits).unwrap_or_default();
            (*id, ratio(value, Signal::mask(bits)))
        });
        shown.collect()
    }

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

    /// Lets every change arrive to its end.
    pub fn settle(&mut self) {
        for _ in 0..MOST_TURNS {
            if self.awake.is_empty() {
                return;
            }
            // First all answer to the same moment, and then all speak.
            let awake = std::mem::take(&mut self.awake);
            let said: Vec<_> = awake
                .into_iter()
                .map(|index| (index, self.answer(&self.parts[index])))
                .filter(|(index, says)| self.parts[*index].says != *says)
                .collect();
            let mut changed = BTreeSet::new();
            for (index, says) in said {
                self.parts[index].says = says;
                changed.extend(self.parts[index].output);
            }
            for line in changed {
                self.hear(line);
            }
        }
    }

    /// Puts together what everybody says in a line, and wakes who reads it.
    pub(super) fn hear(&mut self, line: Line) {
        let writers = self.writers[line].iter().map(|part| self.parts[*part].says);
        let outside = self.outside.values().filter(|(other, _)| *other == line);
        let all = writers.chain(outside.map(|(_, says)| *says));
        let heard = all.fold(Signal::LOOSE, Signal::with).pulled(self.pulls[line]);
        if self.lines[line] != heard {
            self.lines[line] = heard;
            self.awake.extend(self.readers[line].iter().copied());
        }
    }

    fn answer(&self, part: &CircuitPart) -> Signal {
        let chip = &part.chip;
        let read = |line: Option<Line>| line.map(|line| self.lines[line]);
        let first = || part.inputs.first().copied().and_then(read);
        match chip.kind {
            ChipKind::Power => Signal::bit(true),
            ChipKind::Ground => Signal::bit(false),
            ChipKind::Constant => Signal::of(chip.value, chip.bits),
            ChipKind::Push => Signal::bit(self.pressed.contains(&part.id)),
            ChipKind::Clock => {
                let along = (self.now * f64::from(chip.hertz)).rem_euclid(1.0);
                Signal::bit(along >= 0.5)
            }
            ChipKind::Wave => {
                let along = (self.now * f64::from(chip.hertz)).rem_euclid(1.0);
                Signal::of(portion(chip.wave.height(along), chip.bits), chip.bits)
            }
            ChipKind::TriState => {
                let control = read(part.control).unwrap_or(Signal::unknown(1));
                Logic::three_states(first().unwrap_or(Signal::LOOSE), control, chip.bits)
            }
            ChipKind::Schmitt => {
                Logic::schmitt(first().unwrap_or(Signal::LOOSE), part.says, chip.bits)
            }
            ChipKind::Probe | ChipKind::Tunnel | ChipKind::PullUp | ChipKind::PullDown => {
                Signal::LOOSE
            }
            kind => {
                // A pin with nothing joined does not count.
                let inputs: Vec<_> = part.inputs.iter().filter_map(|line| read(*line)).collect();
                Logic::gate(kind, &inputs, chip.bits)
            }
        }
    }
}

/// A part of the largest number, from 0 to 1.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "a height that is seen"
)]
fn portion(level: f64, bits: u8) -> u64 {
    (level.clamp(0.0, 1.0) * Signal::mask(bits) as f64).round() as u64
}

#[expect(clippy::cast_precision_loss, reason = "a height that is seen")]
fn ratio(value: u64, most: u64) -> f64 {
    value as f64 / most.max(1) as f64
}
