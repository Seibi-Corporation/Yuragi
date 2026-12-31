/// How much of the picture is kept, and how large the file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VideoQuality {
    /// To send it by message.
    Light,
    #[default]
    Good,
    /// To edit it later, or to publish it.
    Best,
}

impl VideoQuality {
    pub const ALL: [Self; 3] = [Self::Light, Self::Good, Self::Best];

    /// How coarse the pictures are, at the finest and at the coarsest.
    pub(super) const fn coarse(self) -> [u8; 2] {
        match self {
            Self::Light => [24, 34],
            Self::Good => [16, 28],
            Self::Best => [8, 20],
        }
    }

    /// The most bits of the picture in a second.
    pub(super) const fn bits(self) -> u32 {
        match self {
            Self::Light => 4_000_000,
            Self::Good => 12_000_000,
            Self::Best => 40_000_000,
        }
    }

    /// The bits of the sound in a second.
    pub(super) const fn sound_bits(self) -> u32 {
        match self {
            Self::Light => 128_000,
            Self::Good => 192_000,
            Self::Best => 256_000,
        }
    }
}
