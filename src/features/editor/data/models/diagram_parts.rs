use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use super::{Animation, Background, Connector, Diagram, OwnAnimation, OwnId, Script, Shape};

impl Diagram {
    /// Puts together what a file has. `None` when it does not fit: a repeated
    /// number, or a connector with a missing end.
    #[must_use]
    pub fn from_parts(
        animations: BTreeMap<OwnId, OwnAnimation>,
        shapes: Vec<Shape>,
        connectors: Vec<Connector>,
        scripts: Vec<Script>,
        background: Background,
    ) -> Option<Self> {
        let places: HashSet<_> = shapes.iter().map(|one| one.id).collect();
        let ids = shapes.iter().map(|one| one.id);
        let ids = ids.chain(connectors.iter().map(|one| one.id));
        let mut ids: Vec<_> = ids.collect();
        for script in &scripts {
            ids.push(script.id);
            script.visit(&mut |block| ids.push(block.id));
        }
        let unique: HashSet<_> = ids.iter().collect();
        let last_id = ids.iter().map(|id| id.0).max().unwrap_or_default();
        let is_shape = |id| places.contains(&id);
        // Something can go back to itself, but not to the same pin.
        let are_joined = connectors.iter().all(|one| {
            let has_way = one.from_pin.is_none() || one.from_pin != one.to_pin;
            (one.from != one.to || has_way) && is_shape(one.from) && is_shape(one.to)
        });
        let is_known =
            |animation: &Animation| animation.own().is_none_or(|own| animations.contains_key(&own));
        let mut have_objects = true;
        for script in &scripts {
            have_objects &= is_shape(script.source) && script.is_right();
            script.visit(&mut |block| {
                have_objects &= block.kind.objects().into_iter().all(is_shape);
                have_objects &= block.kind.animation().is_none_or(is_known);
            });
        }
        let are_known = shapes.iter().filter_map(|shape| shape.entrance.as_ref()).all(is_known)
            && animations.values().all(OwnAnimation::is_right);
        let fits = are_known
            && unique.len() == ids.len()
            && are_joined
            && have_objects
            && last_id < u32::MAX;
        let diagram = fits.then(|| Self {
            shapes: shapes.into_iter().collect(),
            connectors: Arc::new(connectors),
            scripts: Arc::new(scripts),
            animations: Arc::new(animations),
            noises: Arc::default(),
            film: Arc::default(),
            last_id,
            book: Arc::default(),
            layers: Arc::default(),
            hidden: Arc::default(),
            background,
            source: None,
        })?;
        let are_joined = diagram.connectors.iter().all(|one| diagram.can_join(one));
        are_joined.then_some(diagram)
    }
}
