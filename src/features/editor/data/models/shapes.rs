use std::collections::HashMap;
use std::sync::Arc;

use super::{ObjectId, Shape};

/// The shapes of a diagram, from the bottom to the top. A copy shares what did
/// not change, so each step to undo costs only what it changed, and a shape is
/// found by its number without looking at the others.
#[derive(Debug, Clone, Default)]
pub struct Shapes {
    list: Arc<Vec<Arc<Shape>>>,
    places: Arc<HashMap<ObjectId, usize>>,
}

impl PartialEq for Shapes {
    fn eq(&self, other: &Self) -> bool {
        let is_same = |(one, two): (&Arc<Shape>, &Arc<Shape>)| Arc::ptr_eq(one, two) || one == two;
        Arc::ptr_eq(&self.list, &other.list)
            || (self.list.len() == other.list.len()
                && self.list.iter().zip(other.list.iter()).all(is_same))
    }
}

impl FromIterator<Shape> for Shapes {
    fn from_iter<T: IntoIterator<Item = Shape>>(shapes: T) -> Self {
        let mut all =
            Self { list: Arc::new(shapes.into_iter().map(Arc::new).collect()), ..Self::default() };
        all.find_places();
        all
    }
}

impl Shapes {
    #[must_use]
    pub fn as_slice(&self) -> &[Arc<Shape>] {
        &self.list
    }

    pub fn iter(&self) -> impl Iterator<Item = &Shape> {
        self.list.iter().map(AsRef::as_ref)
    }

    #[must_use]
    pub fn get(&self, id: ObjectId) -> Option<&Shape> {
        self.list.get(*self.places.get(&id)?).map(AsRef::as_ref)
    }

    pub fn get_mut(&mut self, id: ObjectId) -> Option<&mut Shape> {
        let place = *self.places.get(&id)?;
        Arc::make_mut(&mut self.list).get_mut(place).map(Arc::make_mut)
    }

    /// Puts one on top.
    pub fn push(&mut self, shape: Shape) {
        Arc::make_mut(&mut self.places).insert(shape.id, self.list.len());
        Arc::make_mut(&mut self.list).push(Arc::new(shape));
    }

    pub fn retain(&mut self, keep: impl Fn(&Shape) -> bool) {
        Arc::make_mut(&mut self.list).retain(|shape| keep(shape));
        self.find_places();
    }

    /// Sorts them, and those that are equal keep their order.
    pub fn sort_by_key<K: Ord>(&mut self, key: impl Fn(&Shape) -> K) {
        Arc::make_mut(&mut self.list).sort_by_key(|shape| key(shape));
        self.find_places();
    }

    fn find_places(&mut self) {
        let places = self.list.iter().enumerate().map(|(place, shape)| (shape.id, place));
        self.places = Arc::new(places.collect());
    }
}
