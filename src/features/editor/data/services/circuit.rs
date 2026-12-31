use std::collections::{BTreeSet, HashMap};

use super::super::models::{Chip, ChipKind, ObjectId, PinId, Signal};
use super::arithmetic::Arithmetic;
use super::choosing::Choosing;
use super::devices::Devices;
use super::logic::Logic;
use super::memory::{Keep, Memory};
use super::reads::Reads;
use crate::core::theme::YuragiMotion;

/// How many turns a change can take at once. A ring that never rests goes on in
/// the next frame, so it is seen and does not stop the window.
const MOST_TURNS: u32 = 1000;
/// The number of a line in the list.
pub type Line = usize;

/// Where a part touches a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartPin {
    pub id: u32,
    /// `None` when it is not joined.
    pub line: Option<Line>,
    pub bits: u8,
}

/// A part and the lines it touches.
#[derive(Debug, Clone, PartialEq)]
pub struct CircuitPart {
    pub id: ObjectId,
    pub chip: Chip,
    /// What it reads, by the order of its pins.
    pub inputs: Vec<PartPin>,
    /// Where it speaks, and what it says now in each one.
    pub outputs: Vec<PartPin>,
    pub says: Vec<Signal>,
    pub keep: Keep,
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
    /// The parts that write in each line, with the number of their output, and
    /// the ones that read it.
    pub(super) writers: Vec<Vec<(usize, usize)>>,
    pub(super) readers: Vec<Vec<usize>>,
    /// What comes from outside: the switches and the sliders.
    pub(super) outside: HashMap<ObjectId, (Line, Signal)>,
    /// The parts out of the circuit that show a line.
    pub(super) shown: Vec<(ObjectId, Line)>,
    pub(super) pins: HashMap<(ObjectId, Option<u32>), Line>,
    pub(super) pressed: BTreeSet<ObjectId>,
    /// The keys that are down in each device, one in each bit.
    pub(super) keys: HashMap<ObjectId, u64>,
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

    /// What a part remembers.
    #[must_use]
    pub fn keeps(&self, id: ObjectId) -> Option<&Keep> {
        let part = self.parts.iter().find(|part| part.id == id)?;
        part.chip.kind.remembers().then_some(&part.keep)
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
            self.wake(id);
        }
    }

    fn wake(&mut self, id: ObjectId) {
        let parts = self.parts.iter().enumerate();
        self.awake.extend(parts.filter(|(_, part)| part.id == id).map(|(index, _)| index));
    }

    /// The keys of a device that are down, one in each bit.
    #[must_use]
    pub fn keys(&self, id: ObjectId) -> u64 {
        self.keys.get(&id).copied().unwrap_or_default()
    }

    pub fn set_keys(&mut self, id: ObjectId, keys: u64) {
        if self.keys.insert(id, keys) != Some(keys) {
            self.wake(id);
        }
    }

    /// Letters for a keyboard, that wait there.
    pub fn type_in(&mut self, id: ObjectId, letters: impl IntoIterator<Item = u8>) {
        if let Some(part) = self.parts.iter_mut().find(|part| part.id == id) {
            part.keep.cells.extend(letters.into_iter().map(u64::from));
            self.wake(id);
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
            let said: Vec<_> = awake.into_iter().map(|index| (index, self.answer(index))).collect();
            let mut changed = BTreeSet::new();
            for (index, says) in said {
                let part = &mut self.parts[index];
                let both = part.says.iter().zip(&says).zip(&part.outputs);
                changed.extend(
                    both.filter(|((was, now), _)| was != now).filter_map(|(_, pin)| pin.line),
                );
                part.says = says;
            }
            for line in changed {
                self.hear(line);
            }
        }
    }

    /// Puts together what everybody says in a line, and wakes who reads it.
    pub(super) fn hear(&mut self, line: Line) {
        let says = |&(part, output): &(usize, usize)| {
            let part: &CircuitPart = &self.parts[part];
            (part.says[output], part.outputs[output].bits)
        };
        let outside = self.outside.values().filter(|(other, _)| *other == line);
        let outside = outside.map(|(_, says)| (*says, self.widths[line]));
        let all = self.writers[line].iter().map(says).chain(outside);
        let (mut heard, mut widest) = (Signal::LOOSE, None);
        for (says, bits) in all.filter(|(says, _)| *says != Signal::LOOSE) {
            heard = heard.with(says);
            widest = widest.max(Some(bits));
        }
        // A small number in a large line has zeros on its left.
        if let Some(bits) = widest {
            heard = heard.pulled(Signal::of(0, Signal::MOST_BITS).at(bits));
        }
        let heard = heard.pulled(self.pulls[line]);
        if self.lines[line] != heard {
            self.lines[line] = heard;
            self.awake.extend(self.readers[line].iter().copied());
        }
    }

    /// What a part says now in each output.
    fn answer(&mut self, index: usize) -> Vec<Signal> {
        let part = &mut self.parts[index];
        let reads = Reads { chip: &part.chip, pins: &part.inputs, lines: &self.lines };
        let chip = &part.chip;
        let first = || reads.signal(PinId::FIRST).unwrap_or(Signal::LOOSE);
        let along = || (self.now * f64::from(chip.hertz)).rem_euclid(1.0);
        let one = match chip.kind {
            ChipKind::Power => Signal::of(u64::MAX, Signal::MOST_BITS),
            ChipKind::Ground => Signal::of(0, Signal::MOST_BITS),
            ChipKind::Constant => Signal::of(chip.value, chip.bits),
            ChipKind::Push => Signal::bit(self.pressed.contains(&part.id)),
            ChipKind::Clock => Signal::bit(along() >= 0.5),
            ChipKind::Wave => Signal::of(portion(chip.wave.height(along()), chip.bits), chip.bits),
            ChipKind::TriState => {
                let control = reads.signal(PinId::CONTROL).unwrap_or(Signal::unknown(1));
                Logic::three_states(first(), control, chip.bits)
            }
            ChipKind::Schmitt => Logic::schmitt(first(), part.says[0], chip.bits),
            ChipKind::Probe | ChipKind::Tunnel | ChipKind::PullUp | ChipKind::PullDown => {
                return Vec::new();
            }
            kind if kind.has_parts() || kind.is_chooser() || kind == ChipKind::Transceiver => {
                return Choosing::answer(&reads);
            }
            kind if kind.is_device() || kind == ChipKind::Cpu => {
                let keys = self.keys.get(&part.id).copied().unwrap_or_default();
                return Devices::answer(&reads, &mut part.keep, keys);
            }
            kind if kind.remembers() => return Memory::answer(&reads, &mut part.keep),
            kind if kind.is_card() || kind == ChipKind::Alu => {
                let answers = Arithmetic::answer(&reads);
                let outputs = part.outputs.iter().enumerate();
                let says = outputs.map(|(index, pin)| match &answers {
                    Some(answers) => Signal::of(answers[index], pin.bits),
                    None => Signal::unknown(pin.bits),
                });
                return says.collect();
            }
            // A pin with nothing joined does not count.
            kind => Logic::gate(kind, &reads.joined(), chip.bits),
        };
        vec![one]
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
