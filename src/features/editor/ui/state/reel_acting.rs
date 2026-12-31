//! The objects that are used by the timeline: they do what they do when a person
//! presses them, with their movement, their sound and their rules.

use egui::Context;

use super::super::super::data::models::{Diagram, ObjectId};
use super::super::super::data::services::Player;
use super::EditorState;

/// A copy of the diagram where that happens, so the drawing does not change.
#[derive(Debug)]
pub(super) struct Actor {
    player: Player,
    /// The moment that it goes for.
    time: f32,
}

impl EditorState {
    /// The diagram as it is seen now: the drawing, or what the timeline did.
    #[must_use]
    pub fn scene(&self) -> &Diagram {
        self.actor.as_ref().map_or(&self.diagram, |actor| actor.player.diagram())
    }

    /// The timeline took it away.
    #[must_use]
    pub fn is_away(&self, id: ObjectId) -> bool {
        self.actor.as_ref().is_some_and(|actor| actor.player.is_hidden(id))
    }

    /// Uses what has to be used between two moments.
    pub(super) fn act(&mut self, ctx: &Context, from: f32, to: f32) {
        let film = self.diagram.film();
        // It began again from the start.
        let is_again = to < from;
        let used = if is_again {
            [film.used(from, f32::INFINITY), film.used(0.0, to)].concat()
        } else {
            film.used(from, to)
        };
        if let Some(player) = &mut self.player {
            for id in used {
                player.press(id);
            }
            self.follow_cues();
            return;
        }
        if is_again {
            self.stop_acting();
        }
        if self.actor.is_none() {
            if used.is_empty() {
                return;
            }
            let mut player = Player::start(&self.diagram);
            // How each one comes in is what the timeline says.
            player.take_cues();
            self.actor = Some(Actor { player, time: from });
        }
        let clock = ctx.input(|input| input.time);
        let Some(actor) = &mut self.actor else { return };
        actor.time = to;
        actor.player.go_on(clock);
        for id in used {
            actor.player.press(id);
        }
        let cues = actor.player.take_cues();
        self.show_cues(cues);
    }

    /// The person went to another moment, or changed something.
    pub(super) fn act_until_moved(&mut self) {
        let is_there = |actor: &Actor| (actor.time - self.reel.time).abs() < f32::EPSILON;
        if !self.reel.is_playing && self.actor.as_ref().is_some_and(|actor| !is_there(actor)) {
            self.stop_acting();
        }
    }

    pub(super) fn stop_acting(&mut self) {
        if self.actor.take().is_some() {
            self.stage.clear();
        }
    }
}
