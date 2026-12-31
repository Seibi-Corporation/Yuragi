use std::fmt;
use std::sync::Arc;

use crate::core::theme::YuragiMotion;

/// A song, a noise or a voice inside a diagram. Its copies share the same
/// samples.
#[derive(Clone)]
pub struct Sound(Arc<Content>);

struct Content {
    /// The file as it came, to keep it as good and as small as it was.
    bytes: Vec<u8>,
    wave: Wave,
    /// The lowest and the highest of each little stretch, to draw it.
    peaks: Vec<[f32; 2]>,
}

/// The samples of a sound: one after another for each side that it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wave {
    /// How many of each side there are in a second.
    pub rate: u32,
    /// One, or the left and the right.
    pub sides: usize,
    pub samples: Vec<i16>,
}

impl Wave {
    pub const LOUDEST: f32 = i16::MAX as f32;

    #[must_use]
    pub fn frames(&self) -> usize {
        self.samples.len() / self.sides.max(1)
    }

    #[must_use]
    pub fn seconds(&self) -> f32 {
        (self.frames() as f64 / f64::from(self.rate.max(1))) as f32
    }

    /// A side at a moment, from -1 to 1. Between two samples it goes straight.
    #[must_use]
    pub fn at(&self, seconds: f64, side: usize) -> f32 {
        let place = seconds * f64::from(self.rate);
        if place < 0.0 {
            return 0.0;
        }
        let first = place as usize;
        let side = side.min(self.sides.saturating_sub(1));
        let sample = |frame: usize| {
            let sample = self.samples.get(frame * self.sides + side);
            sample.map_or(0.0, |sample| f32::from(*sample) / Self::LOUDEST)
        };
        let along = (place - first as f64) as f32;
        egui::lerp(sample(first)..=sample(first + 1), along)
    }

    fn peaks(&self) -> Vec<[f32; 2]> {
        let long = (self.rate as f32 / YuragiMotion::SOUND_PEAKS).max(1.0) as usize;
        let stretches = self.samples.chunks(long * self.sides.max(1));
        let peak = |stretch: &[i16]| {
            let ends = [stretch.iter().min(), stretch.iter().max()];
            ends.map(|end| end.map_or(0.0, |end| f32::from(*end) / Self::LOUDEST))
        };
        stretches.map(peak).collect()
    }
}

impl Sound {
    #[must_use]
    pub fn new(bytes: Vec<u8>, wave: Wave) -> Self {
        let peaks = wave.peaks();
        Self(Arc::new(Content { bytes, wave, peaks }))
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.0.bytes
    }

    #[must_use]
    pub fn wave(&self) -> &Wave {
        &self.0.wave
    }

    #[must_use]
    pub fn seconds(&self) -> f32 {
        self.0.wave.seconds()
    }

    /// The lowest and the highest between two moments.
    #[must_use]
    pub fn peak(&self, from: f32, to: f32) -> [f32; 2] {
        let place = |seconds: f32| (seconds.max(0.0) * YuragiMotion::SOUND_PEAKS) as usize;
        let last = self.0.peaks.len();
        let first = place(from).min(last);
        let peaks = &self.0.peaks[first..place(to).saturating_add(1).clamp(first, last)];
        let ends = peaks.iter().copied();
        ends.reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])]).unwrap_or_default()
    }
}

impl PartialEq for Sound {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.bytes == other.0.bytes
    }
}

impl fmt::Debug for Sound {
    /// Without its samples, which nobody can read.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple(stringify!(Sound)).field(&self.seconds()).finish()
    }
}
