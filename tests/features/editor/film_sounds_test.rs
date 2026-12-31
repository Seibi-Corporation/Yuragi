//! Sounds in the timeline: a file, its place, what is heard, and the voice.

use std::fs;

use yuragi::core::errors::Failure;
use yuragi::core::platform::SoundFormat;
use yuragi::features::editor::{
    DiagramFile, EditorState, Film, FilmGrip, FilmPiece, Notice, SoundMixer, SoundReader,
};

use crate::helpers::fake_sound::FakeSound;
use crate::helpers::sample_film::carry;
use crate::helpers::sample_sound::{draw_sounds, hum, sound};
use crate::helpers::{AppHarness, Scene};

const NEAR: f32 = 0.002;

fn one(seconds: f32) -> (EditorState, FilmPiece) {
    let mut state = EditorState::default();
    state.add_sound("Song".to_owned(), sound(seconds, 200.0), 1.0);
    let piece = state.reel.selected.unwrap();
    (state, piece)
}

fn span(state: &EditorState, piece: FilmPiece) -> [f32; 2] {
    let (start, end) = state.diagram().film().span(piece).unwrap();
    [start, end]
}

fn is_near(found: [f32; 2], expected: [f32; 2]) -> bool {
    found.iter().zip(expected).all(|(a, b)| (a - b).abs() < Film::FRAME)
}

fn mixer(state: &EditorState) -> SoundMixer {
    SoundMixer { clips: state.diagram().film().sounds.clone() }
}

#[test]
fn a_voice_is_a_file_that_can_be_read_again() {
    let voice = sound(0.5, 300.0);
    assert!(voice.bytes().starts_with(b"RIFF"));
    let read = SoundReader::read(voice.bytes().to_vec()).unwrap();
    assert_eq!(read.wave(), voice.wave());
    assert!((read.seconds() - 0.5).abs() < NEAR);
    let [low, high] = read.peak(0.0, 0.5);
    assert!(low < -0.2 && high > 0.2);
}

#[test]
fn what_is_not_a_sound_does_not_come_in() {
    for bytes in [Vec::new(), b"hello".to_vec(), vec![0xFF; 4000]] {
        assert_eq!(SoundReader::read(bytes).unwrap_err(), Failure::NotSound);
    }
}

#[test]
fn the_timeline_is_as_long_as_its_sounds() {
    let (state, piece) = one(9.0);
    assert!(is_near(span(&state, piece), [1.0, 10.0]));
    assert!((state.diagram().film().seconds - 10.0).abs() < Film::FRAME);
}

#[test]
fn a_sound_is_cut_by_its_ends_and_no_more_than_it_has() {
    let (mut state, piece) = one(2.0);
    carry(&mut state, piece, FilmGrip::Start, 0.5, 0.0);
    assert!(is_near(span(&state, piece), [1.5, 3.0]));
    assert!((state.selected_sound().unwrap().from - 0.5).abs() < NEAR);
    carry(&mut state, piece, FilmGrip::End, -0.5, 0.0);
    assert!(is_near(span(&state, piece), [1.5, 2.5]));
    // It gives back what was cut, and there is nothing more.
    carry(&mut state, piece, FilmGrip::Start, -3.0, 0.0);
    carry(&mut state, piece, FilmGrip::End, 3.0, 0.0);
    assert!(is_near(span(&state, piece), [1.0, 3.0]));
    carry(&mut state, piece, FilmGrip::Whole, -4.0, 0.0);
    assert!(is_near(span(&state, piece), [0.0, 2.0]));
}

#[test]
fn two_parts_of_a_sound_are_heard_as_one() {
    let (mut state, _) = one(2.0);
    let before = mixer(&state);
    state.go_to(2.0);
    state.cut_sound();
    assert_eq!(state.diagram().film().sounds.len(), 2);
    let after = mixer(&state);
    for step in 0..200_u16 {
        let time = 1.0 + f64::from(step) * 0.01;
        // Each part has a very short edge.
        if (time - 2.0).abs() > 0.01 && time < 2.98 && time > 1.01 {
            assert!((before.at(time, 0) - after.at(time, 0)).abs() < NEAR, "{time}");
        }
    }
    // They fit in the same row, and a moment out of it cuts nothing.
    assert_eq!(state.diagram().film().sound_rows().len(), 1);
    state.go_to(0.5);
    state.cut_sound();
    assert_eq!(state.diagram().film().sounds.len(), 2);
    state.undo();
    assert_eq!(state.diagram().film().sounds.len(), 1);
}

#[test]
fn what_is_heard_at_once_goes_in_two_rows() {
    let mut state = EditorState::default();
    draw_sounds(&mut state);
    let rows = state.diagram().film().sound_rows();
    assert_eq!(rows, [vec![0], vec![1, 2]], "the voice and the bell share one");
}

#[test]
fn a_sound_comes_in_goes_away_and_is_silent() {
    let (mut state, _) = one(4.0);
    state.change_sound(|clip| (clip.comes, clip.goes, clip.volume) = (1.0, 1.0, 50.0));
    let gain = |state: &EditorState, time: f64| state.selected_sound().unwrap().gain(time);
    let seen = [0.9, 1.5, 3.0, 4.5, 5.1].map(|time| gain(&state, time));
    for (found, expected) in seen.into_iter().zip([0.0, 0.25, 0.5, 0.25, 0.0]) {
        assert!((found - expected).abs() < NEAR, "{seen:?}");
    }
    state.change_sound(|clip| clip.is_muted = true);
    assert!(gain(&state, 3.0) < NEAR);
}

#[test]
fn many_loud_sounds_never_break() {
    let mut state = EditorState::default();
    for _ in 0..8 {
        state.add_sound("Loud".to_owned(), sound(1.0, 150.0), 0.0);
        state.change_sound(|clip| clip.volume = 200.0);
    }
    let mut out = vec![0.0; 16_000];
    let format = SoundFormat { rate: 8000, sides: 2 };
    let end = mixer(&state).fill(0.0, format, &mut out);
    assert!((end - 1.0).abs() < 0.001);
    let most = out.iter().fold(0.0, |most: f32, one| most.max(one.abs()));
    assert!(most <= 1.0 && most > 0.9);
}

#[test]
fn the_sounds_go_in_the_file() {
    let mut state = EditorState::default();
    draw_sounds(&mut state);
    let (first, now) = (state.diagram().film().sounds[1].id, state.reel.time);
    state.select_piece(Some(FilmPiece::Sound(first)));
    state.repeat_piece(FilmPiece::Sound(first));
    assert!(now >= 0.0);
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    assert_eq!(text.matches("UklGR").count(), 3, "the repeated one is there once");
    let read = |text: &str| serde_json::from_str::<DiagramFile>(text).unwrap().into_draft();
    assert_eq!(read(&text).unwrap().diagram.film(), state.diagram().film());
    assert!(read(&text.replace("UklGR", "XXXXX")).is_err());
    assert!(read(&text.replace("\"volume\":60.0", "\"volume\":6000.0")).is_err());
}

fn open(sound: &FakeSound) -> AppHarness {
    let mut harness = Scene::default().open_editor();
    harness.state_mut().editor_mut().room = sound.room();
    harness
}

#[test]
fn the_speakers_play_what_is_seen() {
    let devices = FakeSound::default();
    let mut harness = open(&devices);
    let editor = harness.state_mut().editor_mut();
    editor.add_sound("Song".to_owned(), sound(3.0, 200.0), 0.0);
    editor.go_to(0.5);
    editor.play_film(true);
    harness.run_steps(1);
    let heard = devices.hear(800);
    assert!(heard.iter().any(|sample| sample.abs() > 0.1));
    // A change is heard at once.
    harness.state_mut().editor_mut().change_sound(|clip| clip.is_muted = true);
    harness.run_steps(1);
    assert!(devices.hear(800).iter().all(|sample| sample.abs() < NEAR));
    harness.state_mut().editor_mut().play_film(false);
    harness.run_steps(1);
    assert!(devices.source.borrow().is_none(), "nothing more comes out");
}

#[test]
fn without_speakers_the_timeline_goes_on() {
    let devices = FakeSound { broken: true, ..FakeSound::default() };
    let mut harness = open(&devices);
    let editor = harness.state_mut().editor_mut();
    editor.add_sound("Song".to_owned(), sound(3.0, 200.0), 0.0);
    editor.play_film(true);
    harness.run_steps(12);
    assert!(harness.state().editor().reel.time > 0.3);
    assert_eq!(*devices.plays.borrow(), 1, "they are asked once");
    let notice = harness.state().document().notice();
    assert_eq!(notice, Some(Notice::Failed(Failure::NoSpeaker)));
}

#[test]
fn the_voice_stays_where_it_was_said() {
    let devices = FakeSound::default();
    let mut harness = open(&devices);
    let editor = harness.state_mut().editor_mut();
    editor.toggle_film();
    editor.go_to(2.0);
    editor.record_voice("Voice");
    for _ in 0..10 {
        *devices.voice.borrow_mut() = hum(0.1, 250.0, FakeSound::RATE);
        harness.run_steps(1);
    }
    assert!(*devices.listens.borrow());
    assert!((harness.state().editor().room.voice().unwrap().seconds() - 1.0).abs() < NEAR);
    harness.state_mut().editor_mut().play_film(false);
    assert!(!*devices.listens.borrow(), "the microphone closes");
    let editor = harness.state().editor();
    let clip = editor.selected_sound().unwrap();
    assert_eq!(clip.name, "Voice");
    assert!((clip.start - 2.0).abs() < NEAR && (clip.seconds - 1.0).abs() < NEAR);
    harness.state_mut().editor_mut().undo();
    assert!(harness.state().editor().diagram().film().sounds.is_empty());
}

#[test]
fn a_person_without_microphone_is_told() {
    let devices = FakeSound { broken: true, ..FakeSound::default() };
    let mut harness = open(&devices);
    harness.state_mut().editor_mut().toggle_film();
    harness.state_mut().editor_mut().record_voice("Voice");
    harness.run_steps(2);
    assert!(harness.state().editor().room.voice().is_none());
    assert!(!harness.state().editor().reel.is_playing);
    let notice = harness.state().document().notice();
    assert_eq!(notice, Some(Notice::Failed(Failure::NoMicrophone)));
}

#[test]
fn a_file_of_sound_falls_in_the_timeline() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("my song.wav");
    fs::write(&path, sound(1.0, 200.0).bytes()).unwrap();
    let mut harness = Scene::default().open();
    let ctx = harness.ctx.clone();
    harness.state_mut().open_file(&ctx, path);
    for _ in 0..200 {
        harness.run_steps(1);
        if harness.state().editor().selected_sound().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(harness.state().editor().selected_sound().unwrap().name, "my song");
    assert!(harness.state().editor().shows_sound());
}
