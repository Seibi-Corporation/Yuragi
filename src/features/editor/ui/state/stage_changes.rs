//! What is seen when the diagram changes: what comes, what moves and what goes.

use std::sync::Arc;

use super::super::super::data::models::{Diagram, ObjectId, Shape};
use super::Stage;
use super::stage::part;
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiMotion;

impl Stage {
    /// The diagram changed in one step: what moved goes to its new place, what
    /// is new comes in, and what is not there any more goes out.
    pub fn follow_change(&mut self, before: &Diagram, after: &Diagram) {
        let is_new = |one: &Diagram, other: &Diagram| {
            one.shapes().iter().any(|shape| other.shape(shape.id).is_none())
        };
        let gestures = &self.habits.gestures;
        for (gesture, happened) in
            [(&gestures.appear, is_new(after, before)), (&gestures.leave, is_new(before, after))]
        {
            self.heard.extend(gesture.noise.filter(|_| happened));
        }
        if self.is_still {
            return;
        }
        let is_same = |(one, two): &(&Arc<Shape>, &Arc<Shape>)| Arc::ptr_eq(one, two);
        let (old, new) = (before.shapes(), after.shapes());
        let same = old.iter().zip(new).take_while(is_same).count();
        let (old, new) = (&old[same..], &new[same..]);
        let changed: Vec<_> = new
            .iter()
            .filter(|shape| before.shape(shape.id).is_none_or(|was| was.frame != shape.frame))
            .collect();
        let gone: Vec<_> = old.iter().filter(|shape| after.shape(shape.id).is_none()).collect();
        if changed.len() + gone.len() > YuragiMotion::CROWD {
            return;
        }
        for shape in changed {
            match before.shape(shape.id) {
                Some(was) => self.slide(shape.id, was.frame, shape.frame),
                None => {
                    let habits = std::mem::take(&mut self.habits);
                    if let Some((animation, own)) = habits.appear() {
                        self.animate(shape.id, animation, own);
                    }
                    self.habits = habits;
                }
            }
        }
        if let Some(seconds) = self.habits.line() {
            let new = after.connectors().iter().filter(|one| before.connector(one.id).is_none());
            self.lines.extend(new.map(|one| (one.id, (seconds, None))));
        }
        if let Some(leave) = self.habits.leave() {
            let gone = gone.into_iter().map(|shape| (Arc::clone(shape), leave.clone(), None));
            self.leaving.extend(gone);
        }
    }

    /// How much of a new connector is drawn, from 0 to 1.
    #[must_use]
    pub fn drawn(&self, id: ObjectId) -> f32 {
        let Some((seconds, started)) = self.lines.get(&id) else { return 1.0 };
        let time = self.now - started.unwrap_or(self.now);
        YuragiCurve::EASE_IN_OUT.at(part((time / f64::from(*seconds)).min(1.0)))
    }
}
