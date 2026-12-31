//! The short sounds that answer to something, over whatever is heard.

use super::super::super::data::models::{ReadyNoise, Sound};
use super::super::super::data::services::{NoiseMaker, Shot};
use super::SoundRoom;
use crate::core::theme::YuragiMotion;

impl SoundRoom {
    /// Plays a short sound now.
    pub fn play(&mut self, sound: &Sound, volume: f32) {
        if !self.is_on && !self.is_broken {
            self.start(&[], 0.0);
        }
        if let Ok(mut tape) = self.tape.lock() {
            let gain = volume / YuragiMotion::HUNDRED;
            tape.shots.push(Shot { sound: sound.clone(), gain, along: 0.0 });
        }
    }

    /// One of the sounds of the app. It is made the first time.
    pub fn play_ready(&mut self, kind: ReadyNoise, volume: f32) {
        let sound = self.ready.entry(kind).or_insert_with(|| NoiseMaker::make(kind)).clone();
        self.play(&sound, volume);
    }

    /// A note of a block, so many half tones over the first one.
    pub fn play_note(&mut self, step: u8, volume: f32) {
        let sound = self.notes.entry(step).or_insert_with(|| NoiseMaker::note(step)).clone();
        self.play(&sound, volume);
    }

    /// Nothing goes on, so the speakers rest, after what is still heard ends.
    pub fn settle(&mut self) {
        let is_heard = self.is_on && self.tape.lock().is_ok_and(|tape| !tape.shots.is_empty());
        if !is_heard {
            self.hush();
        }
    }
}
