use std::collections::HashMap;
use std::sync::Arc;

use egui::Vec2;

use super::{Diagram, ObjectId, Shape};

/// What came from a text and comes again after it changed.
impl Diagram {
    /// Puts `new` in the place of the old ones. What says the same as before
    /// is still itself: it keeps its color, its movements and its rules.
    pub fn renew(&mut self, old: &[ObjectId], new: &Self) -> Vec<ObjectId> {
        let by = match (self.only(old).bounds(), new.bounds()) {
            (Some(old), Some(new)) => old.min - new.min,
            _ => Vec2::ZERO,
        };
        let is_old = |id: ObjectId| old.contains(&id);
        Arc::make_mut(&mut self.connectors).retain(|one| !(is_old(one.from) && is_old(one.to)));
        let mut waiting: Vec<_> = old.iter().copied().filter(|id| self.contains(*id)).collect();
        let ids = self.insert(new, by);
        let mut same: HashMap<ObjectId, ObjectId> = HashMap::new();
        // First the ones that did not change, and then the ones with one more
        // line or one less.
        let title = |shape: &Shape| shape.text.lines().next().map(str::to_owned);
        for is_whole in [true, false] {
            for id in &ids {
                let Some(shape) = self.shape(*id).filter(|_| !same.contains_key(id)) else {
                    continue;
                };
                let place = waiting.iter().position(|was| {
                    self.shape(*was).is_some_and(|was| {
                        let says = if is_whole {
                            was.text == shape.text
                        } else {
                            title(was) == title(shape)
                        };
                        was.kind == shape.kind && says
                    })
                });
                if let Some(place) = place {
                    same.insert(*id, waiting.remove(place));
                }
            }
        }
        for (new, was) in &same {
            let Some(shape) = self.shape(*new).cloned() else { continue };
            if let Some(was) = self.shapes.get_mut(*was) {
                was.frame = shape.frame;
                was.text = shape.text;
                was.pins = shape.pins;
                was.group = shape.group;
            }
        }
        let find = |id: ObjectId| same.get(&id).copied().unwrap_or(id);
        for one in Arc::make_mut(&mut self.connectors) {
            (one.from, one.to) = (find(one.from), find(one.to));
        }
        let doubles: Vec<_> = same.keys().copied().collect();
        self.remove(&doubles);
        self.remove(&waiting);
        let ids: Vec<_> = ids.into_iter().map(find).collect();
        // In the order of the new one: its boxes go behind.
        let places: HashMap<_, _> = ids.iter().enumerate().map(|(at, id)| (*id, at + 1)).collect();
        self.shapes.sort_by_key(|shape| places.get(&shape.id).copied().unwrap_or_default());
        ids
    }
}
