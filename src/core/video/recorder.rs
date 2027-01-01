use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;

use egui::{ColorImage, Rect};

use super::{PictureFit, SoundLine, VideoQuality, VideoSize, VideoWriter};
use crate::core::errors::Failure;
use crate::core::platform::SoundFormat;

/// What happens while it records. The moments are in seconds from its start.
pub enum Taped {
    /// What the window shows, and the part of it that goes to the video.
    Picture {
        image: Arc<ColorImage>,
        part: Option<Rect>,
        time: f64,
        ticket: Ticket,
    },
    /// What one of the ears heard until a moment.
    Sound {
        ear: usize,
        samples: Vec<f32>,
        format: SoundFormat,
        time: f64,
    },
    End {
        time: f64,
    },
}

/// The place of a picture in the row of the ones that wait. It is free when the
/// picture is written, or when it never came.
#[derive(Debug)]
pub struct Ticket(Arc<AtomicUsize>);

impl Ticket {
    /// Nothing when there are so many already that another one would be late.
    #[must_use]
    pub fn take(row: &Arc<AtomicUsize>, most: usize) -> Option<Self> {
        let is_free = row.fetch_add(1, Ordering::Relaxed) < most;
        let ticket = Self(Arc::clone(row));
        is_free.then_some(ticket)
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Writes a video of something that happens now. A picture that comes late does
/// not make the rest late.
pub struct Recorder;

impl Recorder {
    pub const RATE: u32 = 30;
    /// The voice, and what the app plays.
    pub const EARS: usize = 2;
    /// How long it waits for a sound that is on its way.
    const LATE: f64 = 0.4;

    /// Works until the end is told, or until nobody can tell anything more.
    pub fn run(path: &Path, quality: VideoQuality, taped: &Receiver<Taped>) -> Result<(), Failure> {
        let mut sound = SoundLine::new(Self::EARS);
        let mut video: Option<(VideoWriter, VideoSize)> = None;
        let (mut shown, mut next) = (Vec::new(), Vec::new());
        let (mut count, mut last) = (0_u32, 0.0);
        while let Ok(one) = taped.recv() {
            let time = match one {
                Taped::Sound { ear, samples, format, time } => {
                    sound.add(ear, &samples, format, time);
                    continue;
                }
                Taped::Picture { image, part, time, ticket: _ticket } => {
                    let seen = part.map_or(image.resolution(), |part| {
                        [part.width().round() as usize, part.height().round() as usize]
                    });
                    let (writer, size) = match &mut video {
                        Some((writer, size)) => (writer, *size),
                        None => {
                            let size = PictureFit::size(seen, Self::RATE);
                            let writer = VideoWriter::new(path, size, quality)?;
                            let (writer, _) = video.insert((writer, size));
                            PictureFit::fill(&image, part, size, &mut shown);
                            (writer, size)
                        }
                    };
                    PictureFit::fill(&image, part, size, &mut next);
                    Self::show(writer, &shown, &mut count, time)?;
                    writer.add_sound(&sound.take(time - Self::LATE))?;
                    std::mem::swap(&mut shown, &mut next);
                    last = time;
                    continue;
                }
                Taped::End { time } => time,
            };
            last = time;
            break;
        }
        // Without a picture there is no video.
        let Some((mut writer, _)) = video else { return Err(Failure::VideoFailed) };
        Self::show(&mut writer, &shown, &mut count, last)?;
        writer.add_sound(&sound.take(f64::from(count) / f64::from(Self::RATE)))?;
        writer.finish()
    }

    /// The same picture until a moment, as many times as it takes.
    fn show(
        writer: &mut VideoWriter,
        shown: &[egui::Color32],
        count: &mut u32,
        until: f64,
    ) -> Result<(), Failure> {
        while f64::from(*count) < until * f64::from(Self::RATE) {
            writer.add_picture(shown)?;
            *count += 1;
        }
        Ok(())
    }
}
