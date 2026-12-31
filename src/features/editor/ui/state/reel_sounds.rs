//! The sounds of the timeline while a person works on it.

use egui::Context;

use super::super::super::data::models::{Film, FilmPiece, Sound, SoundClip};
use super::super::super::data::services::{SoundReader, Tone};
use super::{Change, EditorState};
use crate::core::errors::Failure;
use crate::core::theme::YuragiMotion;

impl EditorState {
    /// Puts in the timeline the sounds that are ready. Says what went wrong.
    pub fn receive_sounds(&mut self) -> Option<Failure> {
        for (name, time, sound) in self.room.arrived() {
            self.add_sound(name, sound, time);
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
            self.room.hush();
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
