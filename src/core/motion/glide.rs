/// How fast it arrives. In a quarter of a second nothing is left to see.
const HURRY: f32 = 26.0;
/// Less than this has arrived.
const REST: f32 = 0.001;

/// How far something is from where it has to be, while it gets there. When the
/// place changes half way it goes on from where it is and with its speed, so it
/// never jumps. It takes the same time with any number of frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glide<const N: usize> {
    away: [f32; N],
    speed: [f32; N],
}

impl<const N: usize> Default for Glide<N> {
    fn default() -> Self {
        Self { away: [0.0; N], speed: [0.0; N] }
    }
}

impl<const N: usize> Glide<N> {
    /// The place it goes to moved: now it is this much farther.
    pub fn push(&mut self, by: [f32; N]) {
        for (away, by) in self.away.iter_mut().zip(by) {
            *away += by;
        }
    }

    pub fn go_on(&mut self, seconds: f32) {
        // A spring that arrives as soon as it can without going past, solved
        // for the whole time and not in steps.
        let left = (-HURRY * seconds).exp();
        for (away, speed) in self.away.iter_mut().zip(&mut self.speed) {
            let pull = *speed + HURRY * *away;
            *away = (*away + pull * seconds) * left;
            *speed = (*speed - HURRY * pull * seconds) * left;
        }
    }

    #[must_use]
    pub const fn away(&self) -> [f32; N] {
        self.away
    }

    #[must_use]
    pub fn has_arrived(&self) -> bool {
        let moves = self.speed.iter().map(|speed| speed / HURRY);
        self.away.iter().copied().chain(moves).all(|number| number.abs() < REST)
    }
}
