use std::collections::HashMap;

use super::super::models::ObjectId;

/// One end of a connector. A shape without pins is a point by itself.
pub type Place = (ObjectId, Option<u32>);

/// Puts together the places that are the same line.
#[derive(Default)]
pub struct Joints {
    parents: Vec<usize>,
    pub places: HashMap<Place, usize>,
}

impl Joints {
    pub fn number(&mut self, place: Place) -> usize {
        let new = self.parents.len();
        let number = *self.places.entry(place).or_insert(new);
        if number == new {
            self.parents.push(new);
        }
        number
    }

    pub fn root(&self, mut number: usize) -> usize {
        while self.parents[number] != number {
            number = self.parents[number];
        }
        number
    }

    pub fn join(&mut self, one: Place, two: Place) {
        let (one, two) = (self.number(one), self.number(two));
        let (one, two) = (self.root(one), self.root(two));
        self.parents[one] = two;
    }
}
