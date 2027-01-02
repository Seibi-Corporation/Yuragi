//! The sounds of the timeline while a person works on it.

use egui::Context;

use super::super::super::data::models::{
    BlockKind, Effect, Film, FilmPiece, Noise, ObjectId, Sound, SoundClip,
};
use super::super::super::data::services::{Player, PulseFinder, SoundReader, Tone};
use super::{Change, EditorState};
use crate::core::errors::Failure;
use crate::core::theme::YuragiMotion;

impl EditorState {
    /// Puts in the timeline the sounds that are ready. Says what went wrong.
    pub fn receive_sounds(&mut self) -> Option<Failure> {
        for one in self.room.arrived() {
            match one.block {
                Some(block) => self.give_noise(block, &one.name, &one.sound),
                None => self.add_sound(one.name, one.sound, one.time),
            }
        }
        self.room.take_failure()
    }

    /// Puts a sound at a moment, with the timeline in view.
    pub fn add_sound(&mut self, name: String, sound: Sound, time: f32) {
        let name = name.chars().take(SoundClip::MOST_NAME / 4).collect();
        let new = self.edit_film(None, |film| film.add_sound(name, sound, time));
        self.reel.is_open = true;
        if let Some(id) = new {
            self.select_piece(Some(FilmPiece::Sound(id)));
        }
    }

    /// A piece of a rule plays this sound from now on.
    fn give_noise(&mut self, block: ObjectId, name: &str, sound: &Sound) {
        self.change(None, |diagram| {
            let own = Noise::Own(diagram.keep_noise(name, sound));
            if let Some(block) = diagram.block_mut(block)
                && let BlockKind::Do { effect: Effect::Sound { noise, .. }, .. } = &mut block.kind
            {
                *noise = own;
            }
        });
        self.room.play(sound, Noise::VOLUME);
    }

    /// Plays a sound of the app or of the diagram, once.
    pub fn hear(&mut self, noise: Noise, volume: f32) {
        match noise {
            Noise::Ready(kind) => self.room.play_ready(kind, volume),
            Noise::Own(id) => {
                let diagram = self.player.as_ref().map_or(&self.diagram, Player::diagram);
                if let Some(sound) = diagram.noises().get(&id).map(|kept| kept.sound.clone()) {
                    self.room.play(&sound, volume);
                }
            }
        }
    }

    #[must_use]
    pub fn selected_sound(&self) -> Option<&SoundClip> {
        let Some(FilmPiece::Sound(id)) = self.reel.selected else { return None };
        self.diagram.film().sound(id)
    }

    /// The panel of a sound is in view: there is nothing else selected.
    #[must_use]
    pub fn shows_sound(&self) -> bool {
        self.reel.is_open && self.selection.is_empty() && self.selected_sound().is_some()
    }

    /// Changes the selected sound.
    pub fn change_sound(&mut self, edit: impl FnOnce(&mut SoundClip)) {
        let Some(FilmPiece::Sound(id)) = self.reel.selected else { return };
        self.edit_film(Some(Change::Film), |film| {
            if let Some(clip) = film.sound_mut(id) {
                edit(clip);
            }
        });
    }

    /// Looks for the rhythm of the selected sound, or leaves it.
    pub fn turn_rhythm(&mut self) {
        self.change_sound(|clip| {
            clip.pulses = match clip.pulses {
                Some(_) => None,
                None => Some(PulseFinder::find(clip.sound.wave())),
            };
        });
        self.close_step();
    }

    /// Takes the movements to the rhythm of the selected sound.
    pub fn follow_rhythm(&mut self, is_each: bool) {
        let Some(FilmPiece::Sound(id)) = self.reel.selected else { return };
        self.edit_film(None, |film| film.follow_taps(id, is_each));
    }

    /// Cuts the selected sound in two at this moment.
    pub fn cut_sound(&mut self) {
        let Some(FilmPiece::Sound(id)) = self.reel.selected else { return };
        let time = self.reel.time;
        if let Some(new) = self.edit_film(None, |film| film.cut_sound(id, time)) {
            self.reel.selected = Some(FilmPiece::Sound(new));
        }
    }

    /// Records the voice from this moment on, while the timeline plays.
    pub fn record_voice(&mut self, name: &str) {
        self.play_film(true);
        let start = self.reel.time;
        if !self.room.record(name.to_owned(), start) {
            self.reel.is_playing = false;
        }
    }

    /// Stops the microphone and leaves the voice where it was said.
    pub fn finish_voice(&mut self) {
        let Some(voice) = self.room.finish_voice() else { return };
        self.reel.is_playing = false;
        if voice.seconds() >= Film::FRAME {
            let sound = SoundReader::from_voice(&voice.samples, voice.rate);
            self.add_sound(voice.name, sound, voice.start);
        }
    }

    /// Another screen comes: nothing is heard from here, and a voice that was
    /// being recorded stays.
    pub fn quiet(&mut self) {
        self.finish_voice();
        self.reel.is_playing = false;
        self.room.hush();
    }

    /// Goes along with what is heard and with what is said.
    pub(super) fn follow_sound(&mut self, ctx: &Context) {
        if self.reel.is_playing {
            let film = self.diagram.film();
            let time = self.room.follow(&film.sounds, self.reel.time);
            self.reel.time = time.clamp(0.0, film.seconds);
        } else if self.player.is_some() {
            self.room.rest();
        } else {
            self.room.settle();
        }
        if let Some(player) = &self.player {
            self.room.buzz(&Tone::of(player));
        }
        self.room.hear();
        let Some(voice) = self.room.voice() else { return };
        // A voice can go past the end, and the timeline waits for it there.
        let end = voice.start + voice.seconds();
        if end >= Film::LONGEST || voice.seconds() >= YuragiMotion::SOUND_LONGEST {
            self.finish_voice();
        }
        ctx.request_repaint();
    }
}
