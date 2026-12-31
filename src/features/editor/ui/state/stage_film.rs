//! What the timeline does to the objects at the moment that is seen.

use super::super::super::data::models::{ObjectId, Pose, Tint};
use super::Stage;

impl Stage {
    /// How much of an object is seen in the timeline, from 0 to 1.
    #[must_use]
    pub fn presence(&self, id: ObjectId) -> f32 {
        let pose = self.film.as_ref().and_then(|film| film.get(&id));
        pose.map_or(1.0, |pose| pose.opacity)
    }

    /// The color that the timeline gives to an object now.
    #[must_use]
    pub fn tint(&self, id: ObjectId) -> Option<Tint> {
        self.tints.get(&id).copied()
    }

    /// The timeline has an object out of its usual look now.
    #[must_use]
    pub fn is_filmed(&self, id: ObjectId) -> bool {
        let pose = self.film.as_ref().and_then(|film| film.get(&id));
        pose.is_some_and(|pose| Pose { opacity: 1.0, ..*pose } != Pose::STILL)
    }
}
