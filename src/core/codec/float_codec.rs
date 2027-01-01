use super::channel;

/// Makes a flat array of floats smaller without losing a bit of any of them. The
/// array goes frame by frame, with its channels one beside another: `x y x y x y`.
/// It is written in chunks, and each one is read without the others. The format is
/// told in `docs/float-codec.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FloatCodec {
    channels: u16,
    /// How many frames each chunk has. The last one can have fewer.
    frames: u32,
}

impl FloatCodec {
    pub(super) const MAGIC: [u8; 4] = *b"yflt";
    pub(super) const VERSION: u8 = 1;
    /// The magic, the version, the channels, the frames of a chunk, and all the
    /// frames that there are.
    pub(super) const HEAD: usize = 4 + 1 + 2 + 4 + 8;
    /// Its size and its sum.
    pub(super) const ENTRY: usize = 4 + 4;
    /// The sum of the head and the list.
    pub(super) const SUM: usize = 4;
    pub const MOST_CHANNELS: u16 = 1024;
    pub const MOST_FRAMES: u32 = 1 << 16;
    /// Eight seconds of a film, more or less.
    pub const FRAMES: u32 = 256;

    /// `None` without channels or frames, or with too many.
    #[must_use]
    pub fn new(channels: u16, frames: u32) -> Option<Self> {
        let is_right = (1..=Self::MOST_CHANNELS).contains(&channels)
            && (1..=Self::MOST_FRAMES).contains(&frames);
        is_right.then_some(Self { channels, frames })
    }

    /// `None` when the last frame does not have all its channels.
    #[must_use]
    pub fn encode(&self, values: &[f32]) -> Option<Vec<u8>> {
        let channels = usize::from(self.channels);
        if !values.len().is_multiple_of(channels) {
            return None;
        }
        let chunks = values.chunks(channels * self.frames as usize);
        let mut list = Vec::with_capacity(chunks.len() * Self::ENTRY);
        let mut body = Vec::new();
        for chunk in chunks {
            let start = body.len();
            for channel in 0..channels {
                let own = chunk.iter().skip(channel).step_by(channels);
                channel::write(own.copied(), &mut body);
            }
            let written = &body[start..];
            list.extend(u32::try_from(written.len()).ok()?.to_le_bytes());
            list.extend(sum(written).to_le_bytes());
        }
        let mut bytes = Vec::with_capacity(Self::HEAD + list.len() + Self::SUM + body.len());
        bytes.extend(Self::MAGIC);
        bytes.push(Self::VERSION);
        bytes.extend(self.channels.to_le_bytes());
        bytes.extend(self.frames.to_le_bytes());
        bytes.extend(((values.len() / channels) as u64).to_le_bytes());
        bytes.extend(list);
        bytes.extend(sum(&bytes).to_le_bytes());
        bytes.extend(body);
        Some(bytes)
    }
}

/// FNV-1a. One byte that changes always gives another sum.
pub(super) fn sum(bytes: &[u8]) -> u32 {
    const START: u32 = 0x811C_9DC5;
    const PRIME: u32 = 0x0100_0193;
    bytes.iter().fold(START, |sum, byte| (sum ^ u32::from(*byte)).wrapping_mul(PRIME))
}
