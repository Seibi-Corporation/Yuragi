use std::f32::consts::TAU;

use egui::pos2;
use yuragi::features::editor::{EditorState, FilmPiece, ShapeKind, Sound, SoundReader};

use super::sample_film::draw_film;
use super::{AppHarness, Scene};

/// A note that goes up and down a few times each second, as a voice does.
pub fn hum(seconds: f32, note: f32, rate: u32) -> Vec<f32> {
    let count = (seconds * rate as f32) as usize;
    let sample = |index: usize| {
        let time = index as f32 / rate as f32;
        let word = (time * 2.2).sin().abs() * (time * 9.0).sin().abs().sqrt();
        (time * note * TAU).sin() * word * 0.8
    };
    (0..count).map(sample).collect()
}

/// Some notes of a string, one after another, each one softer and softer.
pub fn koto(seconds: f32, note: f32, rate: u32) -> Vec<f32> {
    // The steps of an old scale of Japan, in halves of a tone.
    const NOTES: [f32; 12] = [0.0, 7.0, 8.0, 12.0, 8.0, 7.0, 3.0, 2.0, 0.0, 3.0, 7.0, 12.0];
    const APART: f32 = 0.4;
    let count = (seconds * rate as f32) as usize;
    let mut song = vec![0.0; count];
    for (index, step) in NOTES.iter().enumerate() {
        let start = (index as f32 * APART * rate as f32) as usize;
        let tone = note * (step / 12.0).exp2();
        for (place, sample) in song.iter_mut().skip(start).enumerate() {
            let time = place as f32 / rate as f32;
            let string = |part: f32| (time * tone * part * TAU).sin() * (-time * 3.0 * part).exp();
            *sample += (string(1.0) + string(2.0) * 0.5 + string(3.0) * 0.3) * 0.3;
        }
    }
    song
}

/// A drum with a melody over it, and some noise.
pub fn song(seconds: f32, pace: f32) -> Sound {
    const RATE: u32 = 8000;
    let apart = 60.0 / pace;
    let melody = koto(seconds, 220.0, RATE);
    let beaten = melody.into_iter().enumerate().map(|(index, tone)| {
        let time = index as f32 / RATE as f32;
        let (beat, since) = ((time / apart) as u32, time % apart);
        let drum = (since * 90.0 * TAU).sin() * (-since * 18.0).exp();
        // Between two of them, something softer.
        let half = (since - apart / 2.0).max(0.0);
        let plate = (index as f32 * 12.9898).sin() * (-half * 60.0).exp() * 0.2;
        let plate = if half > 0.0 { plate } else { 0.0 };
        let strong = if beat % 4 == 0 { 0.7 } else { 0.5 };
        tone * 0.2 + drum * strong + plate
    });
    SoundReader::from_voice(&beaten.collect::<Vec<_>>(), RATE)
}

pub fn sound(seconds: f32, note: f32) -> Sound {
    SoundReader::from_voice(&hum(seconds, note, 8000), 8000)
}

/// The three ideas with music under them, and a voice over the music.
pub fn draw_sounds(state: &mut EditorState) {
    draw_film(state);
    state.add_sound("Music".to_owned(), sound(4.8, 180.0), 0.0);
    state.change_sound(|clip| {
        clip.volume = 60.0;
        clip.comes = 0.6;
        clip.goes = 1.2;
    });
    state.add_sound("Voice".to_owned(), sound(1.6, 240.0), 0.8);
    state.add_sound("Bell".to_owned(), sound(0.9, 420.0), 3.0);
    state.close_step();
}

impl Scene {
    /// A song with its rhythm in view.
    pub fn open_rhythm(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let id = editor.add_shape(ShapeKind::Ellipse, pos2(0.0, 0.0));
        editor.select([id]);
        editor.add_to_film();
        editor.add_sound("Taiko".to_owned(), song(6.0, 100.0), 0.0);
        editor.turn_rhythm();
        editor.go_to(1.4);
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }

    /// The timeline with sounds, and one of them selected.
    pub fn open_sounds(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_sounds(editor);
        editor.go_to(1.4);
        editor.select_piece(Some(FilmPiece::Sound(0)));
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }
}
