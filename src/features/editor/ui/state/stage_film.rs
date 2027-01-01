//! What the timeline does to the objects at the moment that is seen.

use super::super::super::data::models::{Connector, ObjectId, Pose, Shape, Tint};
use super::{Moment, Stage};
use crate::core::theme::YuragiCanvas;

impl Stage {
    /// How much of an object is seen in the timeline, from 0 to 1.
    #[must_use]
    pub fn presence(&self, id: ObjectId) -> f32 {
        let pose = self.film.as_ref().and_then(|film| film.get(&id));
        pose.map_or(1.0, |pose| pose.opacity)
    }

    /// How much is seen of a shape that can be away in this state.
    #[must_use]
    pub const fn part_of(&self, shape: &Shape) -> f32 {
        match (shape.is_away(), self.shows_away) {
            (false, _) => 1.0,
            (true, true) => YuragiCanvas::AWAY,
            (true, false) => 0.0,
        }
    }

    /// How much is seen of a line: as its ends, and as the state says.
    #[must_use]
    pub fn line_part(&self, one: &Connector, from: &Shape, to: &Shape) -> f32 {
        let part = |shape: &Shape| {
            let is_out = shape.id == one.from && one.look.away.contains(&shape.looks.now());
            if is_out { 0.0 } else { self.part_of(shape) }
        };
        let seen = |shape: &Shape| match self.moment(shape.id) {
            Some(Moment::Morph { was, done }) => {
                egui::lerp(part(was)..=part(shape), done.clamp(0.0, 1.0))
            }
            _ => part(shape),
        };
        let filmed = self.presence(from.id).min(self.presence(to.id));
        filmed * seen(from).min(seen(to))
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
