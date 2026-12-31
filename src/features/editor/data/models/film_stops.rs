use super::Film;

/// The moments where the film waits for who presents.
impl Film {
    pub const MOST_STOPS: usize = 256;

    /// Two moments that are the same picture.
    fn is_same(one: f32, other: f32) -> bool {
        (one - other).abs() < Self::FRAME / 2.0
    }

    #[must_use]
    pub fn stops_at(&self, time: f32) -> bool {
        self.stops.iter().any(|stop| Self::is_same(*stop, time))
    }

    /// Puts a stop at a moment, or takes out the one that is there.
    pub fn toggle_stop(&mut self, time: f32) {
        let time = Self::on_frame(time).clamp(0.0, self.seconds);
        if self.stops_at(time) {
            self.stops.retain(|stop| !Self::is_same(*stop, time));
        } else if self.stops.len() < Self::MOST_STOPS {
            self.stops.push(time);
            self.stops.sort_by(f32::total_cmp);
        }
    }

    /// The first one after a moment, or the end.
    #[must_use]
    pub fn next_stop(&self, time: f32) -> f32 {
        let after = |stop: &&f32| **stop > time + Self::FRAME / 2.0;
        self.stops.iter().find(after).copied().unwrap_or(self.seconds).min(self.seconds)
    }

    /// The last one before a moment, or the start.
    #[must_use]
    pub fn last_stop(&self, time: f32) -> f32 {
        let before = |stop: &&f32| **stop < time - Self::FRAME / 2.0;
        self.stops.iter().rev().find(before).copied().unwrap_or_default()
    }

    pub(super) fn has_right_stops(&self) -> bool {
        self.stops.len() <= Self::MOST_STOPS
            && self.stops.is_sorted_by(|a, b| a < b)
            && self.stops.iter().all(|stop| (0.0..=Self::LONGEST).contains(stop))
    }
}
