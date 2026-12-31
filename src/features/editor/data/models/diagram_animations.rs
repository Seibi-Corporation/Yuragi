use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use super::{Diagram, Film, OwnAnimation, OwnId};

/// The animations of a person that a diagram carries with it.
impl Diagram {
    #[must_use]
    pub fn animations(&self) -> &BTreeMap<OwnId, OwnAnimation> {
        &self.animations
    }

    #[must_use]
    pub fn film(&self) -> &Film {
        &self.film
    }

    /// Says if it is right for this diagram. If it is not, nothing changes.
    pub fn set_film(&mut self, film: Film) -> bool {
        let is_right = film.is_right(|id| self.shape(id).is_some(), &self.animations);
        if is_right {
            self.film = Arc::new(film);
        }
        is_right
    }

    /// Keeps an animation of a person. The one with its same name becomes it,
    /// wherever it is used.
    pub fn keep_animation(&mut self, animation: &OwnAnimation) -> OwnId {
        let same = self.animations.iter().find(|(_, kept)| kept.name == animation.name);
        let id = same.map_or_else(|| self.next_own(), |(id, _)| *id);
        Arc::make_mut(&mut self.animations).insert(id, animation.clone());
        id
    }

    /// The number of one that is exactly the same, or a new one.
    pub(super) fn own_like(&mut self, animation: &OwnAnimation) -> OwnId {
        if let Some((id, _)) = self.animations.iter().find(|(_, kept)| *kept == animation) {
            return *id;
        }
        let id = self.next_own();
        Arc::make_mut(&mut self.animations).insert(id, animation.clone());
        id
    }

    fn next_own(&self) -> OwnId {
        OwnId(self.animations.keys().last().map_or(0, |id| id.0 + 1))
    }

    pub(super) fn forget_unused(&mut self) {
        let entrances = self.shapes.iter().filter_map(|shape| shape.entrance);
        let mut used: HashSet<_> = entrances.filter_map(|animation| animation.own()).collect();
        for script in self.scripts.iter() {
            script.visit(&mut |block| {
                used.extend(block.kind.animation().and_then(|animation| animation.own()));
            });
        }
        used.extend(self.film.own());
        if used.len() < self.animations.len() {
            Arc::make_mut(&mut self.animations).retain(|id, _| used.contains(id));
        }
    }
}
