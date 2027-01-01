/// A voice while it is recorded.
#[derive(Debug, Default)]
pub struct Voice {
    pub name: String,
    /// The moment of the timeline where it starts.
    pub start: f32,
    pub rate: u32,
    pub samples: Vec<f32>,
}

impl Voice {
    #[must_use]
    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / self.rate.max(1) as f32
    }

    /// The loudest between two moments of it.
    #[must_use]
    pub fn peak(&self, from: f32, to: f32) -> f32 {
        let place =
            |time: f32| ((time.max(0.0) * self.rate as f32) as usize).min(self.samples.len());
        let samples = &self.samples[place(from)..place(to).max(place(from))];
        samples.iter().fold(0.0, |most: f32, sample| most.max(sample.abs()))
    }
}
