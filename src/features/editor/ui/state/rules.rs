//! What the objects do, and the test that makes them do it.

use super::super::super::data::models::{Animation, Effect, Event, ObjectId, Rule};
use super::super::super::data::services::Player;
use super::{Change, EditorState};
use crate::core::theme::YuragiSwatch;

impl EditorState {
    /// The test that is going on.
    #[must_use]
    pub const fn player(&self) -> Option<&Player> {
        self.player.as_ref()
    }

    pub const fn player_mut(&mut self) -> Option<&mut Player> {
        self.player.as_mut()
    }

    /// Starts using the diagram. What happens never changes the drawing.
    pub fn start_test(&mut self) {
        self.cancel_gesture();
        self.cancel_text();
        self.select([]);
        self.stage.clear();
        self.player = Some(Player::start(&self.diagram));
        self.follow_cues();
    }

    pub fn stop_test(&mut self) {
        self.player = None;
        self.stage.clear();
    }

    /// Shows the movements that the test asked for.
    pub fn follow_cues(&mut self) {
        for cue in self.player.iter_mut().flat_map(Player::take_cues) {
            self.stage.follow(cue, &self.diagram);
        }
    }

    /// Shows an animation while drawing, and changes nothing.
    pub fn preview(&mut self, id: ObjectId, animation: Animation) {
        let own = animation.own().and_then(|own| self.diagram.animations().get(&own));
        self.stage.animate(id, animation, own);
    }

    pub fn set_entrance(&mut self, id: ObjectId, entrance: Option<Animation>) {
        self.change(Some(Change::Entrance(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.entrance = entrance;
            }
        });
    }

    pub fn set_level(&mut self, id: ObjectId, level: f32) {
        self.change(Some(Change::Level(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.set_level(level);
            }
        });
    }

    /// Adds an action that already does something: it turns the first part
    /// there is, or paints the object itself.
    pub fn add_rule(&mut self, source: ObjectId) {
        let mut parts = self.diagram.shapes().iter().filter(|shape| shape.kind.is_part());
        let part = parts.find(|shape| shape.id != source).map(|shape| shape.id);
        let (target, then) = part
            .map_or((source, Effect::Paint(YuragiSwatch::Amber)), |part| (part, Effect::Toggle));
        let rule = Rule { id: source, source, when: Event::Pressed, only_if: None, then, target };
        self.change(None, |diagram| diagram.add_rule(&rule));
    }

    pub fn set_rule(&mut self, rule: &Rule) {
        self.change(Some(Change::Rule(rule.id)), |diagram| diagram.set_rule(rule));
    }

    pub fn remove_rule(&mut self, id: ObjectId) {
        self.change(None, |diagram| diagram.remove_rule(id));
    }
}
