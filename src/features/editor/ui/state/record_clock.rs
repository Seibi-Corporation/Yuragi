use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use crate::core::platform::SoundFormat;
use crate::core::video::Taped;

/// A clock that can rest. The speakers look at it from their own thread.
#[derive(Debug, Clone)]
pub struct RecordClock(Arc<Mutex<Times>>);

#[derive(Debug)]
struct Times {
    passed: f64,
    /// When it went on, if it does not rest.
    since: Option<Instant>,
}

impl RecordClock {
    pub(super) fn start() -> Self {
        Self(Arc::new(Mutex::new(Times { passed: 0.0, since: Some(Instant::now()) })))
    }

    /// The seconds of the video, or nothing while it rests.
    pub(super) fn now(&self) -> Option<f64> {
        let times = self.0.lock().ok()?;
        Some(times.passed + times.since?.elapsed().as_secs_f64())
    }

    pub(super) fn passed(&self) -> f64 {
        let now = self.now();
        now.unwrap_or_else(|| self.0.lock().map_or(0.0, |times| times.passed))
    }

    pub(super) fn turn(&self) {
        if let Ok(mut times) = self.0.lock() {
            match times.since.take() {
                Some(since) => times.passed += since.elapsed().as_secs_f64(),
                None => times.since = Some(Instant::now()),
            }
        }
    }
}

/// Who hears what the app plays, for the video.
#[derive(Debug, Clone)]
pub struct SoundTap {
    pub(super) taped: Sender<Taped>,
    pub(super) clock: RecordClock,
}

impl SoundTap {
    const EAR: usize = 1;

    pub fn hear(&self, samples: &[f32], format: SoundFormat) {
        if let Some(time) = self.clock.now() {
            let samples = samples.to_vec();
            // It only fails when the video has ended.
            let _ = self.taped.send(Taped::Sound { ear: Self::EAR, samples, format, time });
        }
    }
}
