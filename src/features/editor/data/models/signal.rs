/// What goes through a line: from 1 to 64 bits, and each one can be on, off,
/// loose, or fought over by two parts that say different things.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Signal {
    /// The bits that somebody turns on, and the ones that somebody turns off.
    /// Nobody does either in a loose one, and in a fight there are both.
    high: u64,
    low: u64,
}

/// How a line is, in one word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// Every bit is known.
    Value(u64),
    /// Nobody says what it is.
    Loose,
    /// Two parts say different things, or it comes from something unknown.
    Fight,
}

impl Signal {
    pub const MOST_BITS: u8 = 64;
    pub const LOOSE: Self = Self { high: 0, low: 0 };

    /// A mask with that many bits.
    #[must_use]
    pub const fn mask(bits: u8) -> u64 {
        if bits >= Self::MOST_BITS { u64::MAX } else { (1 << bits) - 1 }
    }

    #[must_use]
    pub const fn of(value: u64, bits: u8) -> Self {
        let mask = Self::mask(bits);
        Self { high: value & mask, low: !value & mask }
    }

    #[must_use]
    pub const fn bit(is_on: bool) -> Self {
        Self::of(if is_on { 1 } else { 0 }, 1)
    }

    /// Unknown in all its bits.
    #[must_use]
    pub const fn unknown(bits: u8) -> Self {
        Self { high: Self::mask(bits), low: Self::mask(bits) }
    }

    /// From the bits that are surely on and off. The rest are unknown.
    #[must_use]
    pub const fn sure(on: u64, off: u64, bits: u8) -> Self {
        let mask = Self::mask(bits);
        Self { high: !off & mask, low: !on & mask }
    }

    /// The bits that are surely on.
    #[must_use]
    pub const fn on(self) -> u64 {
        self.high & !self.low
    }

    /// The bits that are surely off.
    #[must_use]
    pub const fn off(self) -> u64 {
        self.low & !self.high
    }

    /// Two parts that speak on the same line.
    #[must_use]
    pub const fn with(self, other: Self) -> Self {
        Self { high: self.high | other.high, low: self.low | other.low }
    }

    /// The loose bits take what a resistor says, which never fights.
    #[must_use]
    pub const fn pulled(self, weak: Self) -> Self {
        let loose = !(self.high | self.low);
        Self { high: self.high | (weak.high & loose), low: self.low | (weak.low & loose) }
    }

    #[must_use]
    pub const fn read(self, bits: u8) -> Reading {
        let mask = Self::mask(bits);
        if self.high & self.low & mask != 0 {
            Reading::Fight
        } else if (self.high | self.low) & mask != mask {
            Reading::Loose
        } else {
            Reading::Value(self.high & mask)
        }
    }

    /// The number, when every bit is known.
    #[must_use]
    pub const fn value(self, bits: u8) -> Option<u64> {
        if let Reading::Value(value) = self.read(bits) { Some(value) } else { None }
    }

    /// Some of its bits, from one on.
    #[must_use]
    pub const fn slice(self, first: u8, bits: u8) -> Self {
        let mask = Self::mask(bits);
        if first >= Self::MOST_BITS {
            return Self::LOOSE;
        }
        Self { high: (self.high >> first) & mask, low: (self.low >> first) & mask }
    }

    /// Moved up, to be a part of a larger one.
    #[must_use]
    pub const fn at(self, first: u8) -> Self {
        if first >= Self::MOST_BITS {
            return Self::LOOSE;
        }
        Self { high: self.high << first, low: self.low << first }
    }
}
