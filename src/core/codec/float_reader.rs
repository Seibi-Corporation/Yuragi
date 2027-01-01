use std::ops::Range;

use super::channel;
use super::float_codec::{FloatCodec, sum};
use crate::core::errors::Failure;

/// Reads what `FloatCodec` wrote. It looks at the list of chunks when it opens, and
/// at each chunk only when somebody wants it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloatReader<'a> {
    body: &'a [u8],
    channels: usize,
    /// The frames of a chunk, and all of them.
    chunk: usize,
    frames: usize,
    /// Where each chunk ends in the body, and its sum.
    ends: Vec<(usize, u32)>,
}

impl<'a> FloatReader<'a> {
    /// What a file says can be anything: nothing is made larger than what came.
    pub fn open(bytes: &'a [u8]) -> Result<Self, Failure> {
        let (head, rest) = bytes.split_at_checked(FloatCodec::HEAD).ok_or(Failure::Unreadable)?;
        let (magic, head) = head.split_at(FloatCodec::MAGIC.len());
        let (&[version], head) = head.split_first_chunk().ok_or(Failure::Unreadable)?;
        if magic != FloatCodec::MAGIC {
            return Err(Failure::Unreadable);
        }
        if version > FloatCodec::VERSION {
            return Err(Failure::TooNew);
        }
        let read = || {
            let (channels, head) = head.split_first_chunk()?;
            let (chunk, head) = head.split_first_chunk()?;
            let channels = u16::from_le_bytes(*channels);
            let chunk = u32::from_le_bytes(*chunk);
            FloatCodec::new(channels, chunk)?;
            let frames = u64::from_le_bytes(head.try_into().ok()?);
            let frames = usize::try_from(frames).ok()?;
            let (channels, chunk) = (usize::from(channels), chunk as usize);
            let (list, after) =
                rest.split_at_checked(frames.div_ceil(chunk).checked_mul(FloatCodec::ENTRY)?)?;
            let (said, body) = after.split_first_chunk()?;
            if sum(&bytes[..FloatCodec::HEAD + list.len()]) != u32::from_le_bytes(*said) {
                return None;
            }
            let mut ends = Vec::with_capacity(list.len() / FloatCodec::ENTRY);
            let mut end = 0_usize;
            for entry in list.as_chunks::<{ FloatCodec::ENTRY }>().0 {
                let (size, said) = entry.split_first_chunk()?;
                end = end.checked_add(u32::from_le_bytes(*size) as usize)?;
                ends.push((end, u32::from_le_bytes(said.try_into().ok()?)));
            }
            (end == body.len()).then_some(Self { body, channels, chunk, frames, ends })
        };
        read().ok_or(Failure::Unreadable)
    }

    #[must_use]
    pub const fn channels(&self) -> usize {
        self.channels
    }

    /// How many frames there are in all.
    #[must_use]
    pub const fn frames(&self) -> usize {
        self.frames
    }

    /// How many frames each chunk has. The last one can have fewer.
    #[must_use]
    pub const fn chunk_frames(&self) -> usize {
        self.chunk
    }

    #[must_use]
    pub const fn chunks(&self) -> usize {
        self.ends.len()
    }

    /// The flat floats of one chunk. Only that one is read.
    pub fn chunk(&self, index: usize) -> Result<Vec<f32>, Failure> {
        self.read_chunk(index).ok_or(Failure::Unreadable)
    }

    fn read_chunk(&self, index: usize) -> Option<Vec<f32>> {
        let (end, said) = *self.ends.get(index)?;
        let start = index.checked_sub(1).map_or(0, |before| self.ends[before].0);
        let mut bytes = &self.body[start..end];
        if sum(bytes) != said {
            return None;
        }
        let frames = self.chunk.min(self.frames - index * self.chunk);
        // A few bytes cannot ask for a lot of memory.
        if bytes.len() < self.channels * channel::least(frames) {
            return None;
        }
        let mut values = vec![0.0; frames * self.channels];
        for channel in 0..self.channels {
            let own = channel::read(&mut bytes, frames)?;
            let places = values.iter_mut().skip(channel).step_by(self.channels);
            places.zip(own).for_each(|(place, value)| *place = value);
        }
        bytes.is_empty().then_some(values)
    }

    /// The flat floats of some frames. Only their chunks are read.
    pub fn read(&self, frames: Range<usize>) -> Result<Vec<f32>, Failure> {
        if frames.start > frames.end || frames.end > self.frames {
            return Err(Failure::Unreadable);
        }
        let mut values = Vec::new();
        for index in frames.start / self.chunk..frames.end.div_ceil(self.chunk) {
            let first = index * self.chunk;
            let chunk = self.chunk(index)?;
            let last = first + chunk.len() / self.channels;
            let own = frames.start.max(first) - first..frames.end.min(last) - first;
            if !own.is_empty() {
                values.extend(&chunk[own.start * self.channels..own.end * self.channels]);
            }
        }
        Ok(values)
    }

    /// All of them, as they were.
    pub fn decode(&self) -> Result<Vec<f32>, Failure> {
        self.read(0..self.frames)
    }
}
