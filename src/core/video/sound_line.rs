use std::collections::VecDeque;

use super::VideoWriter;
use crate::core::platform::SoundFormat;

/// What several ones hear at the same time, in one line. Each one gives pieces
/// when it can, and each piece has to stay in its moment.
#[derive(Debug)]
pub struct SoundLine {
    /// Where the line starts, in samples of a side.
    start: u64,
    kept: VecDeque<[f32; 2]>,
    ears: Vec<Ear>,
}

#[derive(Debug, Clone, Copy, Default)]
struct Ear {
    /// Where its next piece goes.
    place: f64,
    /// The last thing it heard, to join the pieces.
    last: [f32; 2],
}

impl SoundLine {
    const RATE: f64 = VideoWriter::SOUND_RATE as f64;
    /// A piece that is farther than this from its moment goes to it. Nearer, it
    /// is only that the computer was busy.
    const APART: f64 = Self::RATE * 0.2;

    #[must_use]
    pub fn new(ears: usize) -> Self {
        Self { start: 0, kept: VecDeque::new(), ears: vec![Ear::default(); ears] }
    }

    /// `time` is when the piece ended, in seconds.
    pub fn add(&mut self, ear: usize, samples: &[f32], format: SoundFormat, time: f64) {
        let Some(ear) = self.ears.get_mut(ear) else { return };
        let sides = format.sides.max(1);
        let count = samples.len() / sides;
        if count == 0 {
            return;
        }
        let step = Self::RATE / f64::from(format.rate.max(1));
        let long = count as f64 * step;
        let right = time.mul_add(Self::RATE, -long);
        if (right - ear.place).abs() > Self::APART {
            *ear = Ear { place: right.max(0.0), last: [0.0; 2] };
        }
        let heard = |index: usize| {
            let frame = samples.get(index * sides..).unwrap_or_default();
            let left = frame.first().copied().unwrap_or_default();
            [left, if sides > 1 { frame.get(1).copied().unwrap_or(left) } else { left }]
        };
        let (from, to) = (ear.place.ceil() as u64, (ear.place + long).ceil() as u64);
        for place in from.max(self.start)..to {
            // Between two of the samples that came, there is a bit of both.
            let at = (place as f64 - ear.place) / step;
            let (index, part) = (at.floor(), at.fract() as f32);
            let before = if index < 1.0 { ear.last } else { heard(index as usize - 1) };
            let after = heard((index as usize).min(count - 1));
            let index = (place - self.start) as usize;
            if self.kept.len() <= index {
                self.kept.resize(index + 1, [0.0; 2]);
            }
            if let Some(kept) = self.kept.get_mut(index) {
                for side in 0..2 {
                    kept[side] += (after[side] - before[side]).mul_add(part, before[side]);
                }
            }
        }
        ear.place += long;
        ear.last = heard(count - 1);
    }

    /// What there is until a moment, with both sides. Where nobody heard
    /// anything there is silence.
    pub fn take(&mut self, time: f64) -> Vec<f32> {
        let end = (time.max(0.0) * Self::RATE) as u64;
        let count = end.saturating_sub(self.start) as usize;
        self.start = self.start.max(end);
        let kept = self.kept.len().min(count);
        let heard = self.kept.drain(..kept).flatten();
        let mut heard: Vec<f32> = heard.map(|one| one.clamp(-1.0, 1.0)).collect();
        heard.resize(count * 2, 0.0);
        heard
    }
}
