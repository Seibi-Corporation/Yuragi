//! What the objects do, and the test that makes them do it.

use super::super::super::data::models::{
    Animation, BlockKind, Effect, Event, Noise, ObjectId, Slot,
};
use super::super::super::data::services::{Cue, Player};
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
        self.player = Some(Player::start(&self.diagram.shared()));
        // The diagram of times takes some of the room.
        self.fits_soon |= self.shows_times;
        self.follow_cues();
    }

    pub fn stop_test(&mut self) {
        self.player = None;
        self.table = None;
        self.stage.clear();
        self.go_back_to_drawing();
    }

    /// Shows the diagram of times or not. The circuit stays all in view.
    pub const fn turn_times(&mut self) {
        self.shows_times = !self.shows_times;
        self.fits_soon = true;
    }

    /// Shows the movements that the test asked for.
    pub fn follow_cues(&mut self) {
        let cues = self.player.as_mut().map(Player::take_cues).unwrap_or_default();
        self.show_cues(cues);
    }

    pub(super) fn show_cues(&mut self, cues: Vec<Cue>) {
        let mut turn = None;
        for cue in cues {
            if let Cue::Turn(way) = cue {
                turn = turn.or(Some(way));
            } else if let Cue::Sound { noise, volume } = cue {
                self.hear(noise, volume);
            } else if let Cue::Note(step) = cue {
                self.room.play_note(step, Noise::VOLUME);
            } else {
                self.stage.follow(cue, &self.diagram);
            }
        }
        // The last thing: what was asked of this page goes with it.
        if let Some(way) = turn {
            self.turn_in_use(way);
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
    pub fn add_action(&mut self, source: ObjectId) -> ObjectId {
        let kind = self.first_block(source);
        self.change(None, |diagram| {
            let script = diagram.add_script(source, Event::Pressed);
            diagram.add_block(Slot { script, within: None, index: 0 }, kind);
            script
        })
    }

    /// The most useful piece for an object.
    fn first_block(&self, source: ObjectId) -> BlockKind {
        let mut parts = self.diagram.shapes().iter().filter(|shape| shape.kind.has_level());
        let part = parts.find(|shape| shape.id != source).map(|shape| shape.id);
        part.map_or(
            BlockKind::Do { target: source, effect: Effect::Paint(YuragiSwatch::Amber) },
            |target| BlockKind::Do { target, effect: Effect::Toggle },
        )
    }

    pub fn add_script(&mut self, source: ObjectId, when: Event) -> ObjectId {
        self.change(None, |diagram| diagram.add_script(source, when))
    }

    pub fn set_event(&mut self, script: ObjectId, when: Event) {
        self.change(None, |diagram| diagram.set_event(script, when));
    }

    pub fn remove_script(&mut self, id: ObjectId) {
        self.change(None, |diagram| diagram.remove_script(id));
    }

    pub fn add_block(&mut self, slot: Slot, kind: BlockKind) -> Option<ObjectId> {
        self.change(None, |diagram| diagram.add_block(slot, kind))
    }

    pub fn set_block(&mut self, id: ObjectId, kind: BlockKind) {
        self.change(Some(Change::Block(id)), |diagram| diagram.set_block(id, kind));
    }

    pub fn move_block(&mut self, id: ObjectId, slot: Slot) -> bool {
        self.change(None, |diagram| diagram.move_block(id, slot))
    }

    pub fn remove_block(&mut self, id: ObjectId) {
        self.change(None, |diagram| diagram.take_block(id));
    }
}
