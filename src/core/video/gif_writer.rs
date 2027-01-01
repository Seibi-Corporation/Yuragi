use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use egui::Color32;
use gif::{DisposalMethod, Encoder, Frame, Repeat};

use super::VideoSize;
use crate::core::errors::Failure;

/// Writes an animation that any chat plays by itself, again and again. Each
/// picture only has what changed, so the rest never trembles.
pub struct GifWriter {
    file: Encoder<BufWriter<File>>,
    size: [usize; 2],
    /// How long each picture is seen, in hundredths of a second.
    rest: u16,
    before: Vec<Color32>,
    /// The last one, until it is known how long it stays.
    waiting: Option<Frame<'static>>,
}

impl GifWriter {
    /// Pictures in a second. It counts in hundredths, and this is the smoothest
    /// that all the programs play at its speed.
    pub const RATE: u32 = 33;
    /// How much it looks for the best colors, from 1, the best, to 30.
    const HASTE: i32 = 8;

    pub fn new(path: &Path, size: VideoSize) -> Result<Self, Failure> {
        let file = BufWriter::new(File::create(path).map_err(|_| Failure::Storage)?);
        let encoder = Encoder::new(file, size.width, size.height, &[]);
        let mut file = encoder.map_err(|_| Failure::Storage)?;
        file.set_repeat(Repeat::Infinite).map_err(|_| Failure::Storage)?;
        let rest = u16::try_from(100 / size.rate.max(1)).unwrap_or(1);
        let size = size.pixels();
        Ok(Self { file, size, rest, before: Vec::new(), waiting: None })
    }

    pub fn add(&mut self, pixels: &[Color32]) -> Result<(), Failure> {
        let Some([left, top, right, bottom]) = self.changed(pixels) else {
            if let Some(frame) = &mut self.waiting {
                frame.delay = frame.delay.saturating_add(self.rest);
            }
            return Ok(());
        };
        let (wide, tall) = (right - left, bottom - top);
        let mut colors = Vec::with_capacity(wide * tall * 4);
        for row in top..bottom {
            for column in left..right {
                let index = row * self.size[0] + column;
                let now = pixels.get(index).copied().unwrap_or_default();
                // What is the same is left as it was.
                let is_same = self.before.get(index) == Some(&now);
                colors.extend(if is_same { [0; 4] } else { now.to_array() });
            }
        }
        let side = |one: usize| u16::try_from(one).unwrap_or(u16::MAX);
        let frame = Frame::from_rgba_speed(side(wide), side(tall), &mut colors, Self::HASTE);
        let frame = Frame {
            left: side(left),
            top: side(top),
            delay: self.rest,
            dispose: DisposalMethod::Keep,
            ..frame
        };
        self.before.clear();
        self.before.extend_from_slice(pixels);
        self.write(Some(frame))
    }

    pub fn finish(mut self) -> Result<(), Failure> {
        self.write(None)
    }

    /// The one that waits goes to the file, and the next one waits.
    fn write(&mut self, next: Option<Frame<'static>>) -> Result<(), Failure> {
        let Some(frame) = std::mem::replace(&mut self.waiting, next) else { return Ok(()) };
        self.file.write_frame(&frame).map_err(|_| Failure::Storage)
    }

    /// The part that is not as before: left, top, right and bottom.
    fn changed(&self, pixels: &[Color32]) -> Option<[usize; 4]> {
        let [width, height] = self.size;
        if self.before.len() != pixels.len() {
            return Some([0, 0, width, height]);
        }
        let rows = pixels.chunks_exact(width).zip(self.before.chunks_exact(width));
        let mut part: Option<[usize; 4]> = None;
        for (row, (now, was)) in rows.enumerate() {
            let is_other = |(a, b): (&Color32, &Color32)| a != b;
            let Some(from) = now.iter().zip(was).position(is_other) else { continue };
            let to = now.iter().zip(was).rposition(is_other).unwrap_or(from) + 1;
            part = Some(part.map_or([from, row, to, row + 1], |[left, top, right, _]| {
                [left.min(from), top, right.max(to), row + 1]
            }));
        }
        part
    }
}
