use serde::{Deserialize, Serialize};

/// How a movement speeds up and slows down: a curve from (0, 0) to (1, 1) that
/// two handles bend. Across is the time, and up is how much is done.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct YuragiCurve {
    /// The handle of the start. Across it stays between 0 and 1.
    pub start: [f32; 2],
    /// The handle of the end.
    pub end: [f32; 2],
}

impl Default for YuragiCurve {
    fn default() -> Self {
        Self::EASE_OUT
    }
}

impl YuragiCurve {
    pub const LINEAR: Self = Self::new([0.25, 0.25], [0.75, 0.75]);
    pub const EASE_IN: Self = Self::new([0.55, 0.0], [0.9, 0.5]);
    pub const EASE_OUT: Self = Self::new([0.1, 0.5], [0.45, 1.0]);
    pub const EASE_IN_OUT: Self = Self::new([0.65, 0.0], [0.35, 1.0]);
    /// Goes past the end and comes back.
    pub const OVERSHOOT: Self = Self::new([0.3, 1.5], [0.6, 1.0]);
    /// Steps back before it goes.
    pub const ANTICIPATE: Self = Self::new([0.4, -0.5], [0.7, 1.0]);

    /// How far up and down a handle can go.
    pub const LOWEST: f32 = -0.6;
    pub const HIGHEST: f32 = 1.6;

    #[must_use]
    pub const fn new(start: [f32; 2], end: [f32; 2]) -> Self {
        Self { start, end }
    }

    /// The same curve with its handles inside the limits.
    #[must_use]
    pub fn within_limits(self) -> Self {
        let keep = |[x, y]: [f32; 2]| [x.clamp(0.0, 1.0), y.clamp(Self::LOWEST, Self::HIGHEST)];
        Self { start: keep(self.start), end: keep(self.end) }
    }

    #[must_use]
    pub fn is_finite(self) -> bool {
        self.start.iter().chain(&self.end).all(|number| number.is_finite())
    }

    /// How much is done at a moment, both from 0 to 1.
    #[must_use]
    pub fn at(self, time: f32) -> f32 {
        let time = time.clamp(0.0, 1.0);
        if time <= 0.0 || time >= 1.0 {
            return time;
        }
        // Across, the curve only goes forward, so halving always finds it.
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..24 {
            let middle = f32::midpoint(low, high);
            if bend(self.start[0], self.end[0], middle) < time {
                low = middle;
            } else {
                high = middle;
            }
        }
        bend(self.start[1], self.end[1], f32::midpoint(low, high))
    }

    /// A point of the drawing of the curve, from 0 to 1 along it.
    #[must_use]
    pub fn point(self, along: f32) -> [f32; 2] {
        [bend(self.start[0], self.end[0], along), bend(self.start[1], self.end[1], along)]
    }
}

/// A cubic from 0 to 1 with two handles in between.
fn bend(first: f32, second: f32, along: f32) -> f32 {
    let left = 1.0 - along;
    3.0 * left * left * along * first + 3.0 * left * along * along * second + along.powi(3)
}
