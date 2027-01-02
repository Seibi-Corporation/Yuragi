use serde::{Deserialize, Serialize};

/// Until when nothing is said, in seconds since 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Reminder {
    pub not_before: u64,
}

impl Reminder {
    const DAY: u64 = 24 * 60 * 60;

    #[must_use]
    pub const fn tomorrow(now: u64) -> Self {
        Self { not_before: now + Self::DAY }
    }

    /// Also when the clock of the computer was moved back: never more than a day.
    #[must_use]
    pub const fn is_time(self, now: u64) -> bool {
        now >= self.not_before || self.not_before - now > Self::DAY
    }
}
