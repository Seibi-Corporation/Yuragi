use std::collections::{HashMap, HashSet};

use super::super::models::{ChipKind, Connector, Diagram, ObjectId, PinId, Shape, ShapeKind};
use super::joints::Place;

/// A file can say that a part has many inside, and each one of them many more.
const MOST_PARTS: usize = 50_000;

/// All the parts of a diagram, with the ones that are inside others, as if
/// everything were drawn in the same place.
#[derive(Default)]
pub struct FlatCircuit {
    pub parts: Vec<Shape>,
    /// The places that are the same line.
    pub joined: Vec<(Place, Place)>,
    /// The ones that only pass the line along: the tunnels, and the ends of the
    /// circuits that are inside.
    pub passes: HashSet<ObjectId>,
    last_id: u32,
}

impl FlatCircuit {
    #[must_use]
    pub fn of(diagram: &Diagram) -> Self {
        let shapes = diagram.shapes().iter().map(|shape| shape.id.0);
        let connectors = diagram.connectors().iter().map(|one| one.id.0);
        let last_id = shapes.chain(connectors).max().unwrap_or_default();
        let mut flat = Self { last_id, ..Self::default() };
        flat.add(diagram, None);
        flat
    }

    fn next_id(&mut self) -> ObjectId {
        self.last_id = self.last_id.saturating_add(1);
        ObjectId(self.last_id)
    }

    /// `owner` is the part that has this diagram inside.
    fn add(&mut self, diagram: &Diagram, owner: Option<ObjectId>) {
        let mut ids = HashMap::new();
        let mut tunnels: HashMap<&str, ObjectId> = HashMap::new();
        for shape in diagram.shapes() {
            let id = if owner.is_some() { self.next_id() } else { shape.id };
            ids.insert(shape.id, id);
            let Some(chip) = shape.chip else {
                if owner.is_some() {
                    self.passes.insert(id);
                }
                continue;
            };
            match chip.kind {
                ChipKind::Tunnel => {
                    self.passes.insert(id);
                    // The ones with the same name are one line, but only in
                    // their own diagram.
                    if !shape.text.is_empty() {
                        let first = *tunnels.entry(&shape.text).or_insert(id);
                        self.join((first, Some(PinId::FIRST)), (id, Some(PinId::FIRST)));
                    }
                    self.parts.push(Shape { id, ..Shape::clone(shape) });
                }
                ChipKind::Own => {
                    self.passes.insert(id);
                    if let Some(inner) = &shape.inner
                        && self.parts.len() < MOST_PARTS
                    {
                        self.add(inner, Some(id));
                    }
                }
                // Somebody else presses it from outside.
                ChipKind::Push if owner.is_some() => {
                    self.passes.insert(id);
                }
                _ => self.parts.push(Shape { id, ..Shape::clone(shape) }),
            }
        }
        for one in diagram.connectors() {
            let Connector { from, to, from_pin, to_pin, .. } = one;
            if let (Some(from), Some(to)) = (ids.get(from), ids.get(to)) {
                self.join((*from, *from_pin), (*to, *to_pin));
            }
        }
        let Some(owner) = owner else { return };
        for (id, ..) in diagram.ends() {
            let shape = diagram.shape(id);
            let pin = shape.filter(|shape| shape.kind == ShapeKind::Chip).and_then(|shape| {
                let is_push = shape.chip?.kind == ChipKind::Push;
                Some(if is_push { PinId::OUT } else { PinId::FIRST })
            });
            if let Some(inside) = ids.get(&id) {
                self.join((owner, Some(id.0)), (*inside, pin));
            }
        }
    }

    fn join(&mut self, one: Place, two: Place) {
        self.joined.push((one, two));
    }
}
