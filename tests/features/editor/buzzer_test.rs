//! The buzzer: when it sounds, how high, and what the speakers get.

use egui::Key;
use yuragi::core::platform::SoundFormat;
use yuragi::features::editor::{
    Chip, ChipKind, EditorState, ObjectId, PinId, Tone, ToneMixer, WaveForm,
};

use crate::helpers::Scene;
use crate::helpers::bench::Bench;
use crate::helpers::fake_sound::FakeSound;
use crate::helpers::sample_logic::draw_song;

const FORMAT: SoundFormat = SoundFormat { rate: 8000, sides: 1 };

fn hertz(bench: &Bench) -> Vec<f32> {
    Tone::of(bench.player()).iter().map(|tone| tone.hertz).collect()
}

fn loudest(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |most: f32, one| most.max(one.abs()))
}

#[test]
fn it_sounds_while_its_line_is_on() {
    let chip = Chip { value: 300, ..Chip::new(ChipKind::Buzzer) };
    let mut bench = Bench::new(chip, &[], &[PinId::FIRST]);
    assert!(hertz(&bench).is_empty());
    bench.set(PinId::FIRST, 1);
    assert_eq!(hertz(&bench), [300.0], "nobody says a note");
    bench.set(PinId::FIRST, 0);
    assert!(hertz(&bench).is_empty());
}

#[test]
fn a_number_is_a_note() {
    let mut bench = Bench::new(Chip::new(ChipKind::Buzzer), &[], &[PinId::FIRST, PinId::SECOND]);
    bench.set(PinId::FIRST, 1);
    for (note, expected) in [(69, 440.0), (81, 880.0), (57, 220.0), (60, 261.63), (255, 20_000.0)] {
        bench.set(PinId::SECOND, note);
        assert!((hertz(&bench)[0] - expected).abs() < 0.1, "{note}: {:?}", hertz(&bench));
    }
}

#[test]
fn it_comes_and_goes_without_a_click() {
    let tone = Tone { id: ObjectId(1), hertz: 100.0, wave: WaveForm::Sine };
    let mut mixer = ToneMixer::default();
    let mut all = Vec::new();
    for tones in [&[tone][..], &[], &[Tone { hertz: 150.0, ..tone }]] {
        mixer.set(tones);
        let mut out = vec![0.0; 1600];
        mixer.fill(FORMAT, &mut out);
        all.extend(out);
    }
    assert!(loudest(&all[..1600]) > 0.15);
    assert!(loudest(&all[1800..3200]) < 0.001, "it is off");
    assert!(all.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 0.04));
}

#[test]
fn a_circuit_is_heard_while_it_is_used() {
    let devices = FakeSound::default();
    let mut harness = Scene::default().open_editor();
    let editor = harness.state_mut().editor_mut();
    editor.room = devices.room();
    let [switch, ..] = draw_song(editor);
    harness.run_steps(2);
    harness.key_press(Key::F5);
    harness.run_steps(3);
    assert_eq!(*devices.plays.borrow(), 0, "the speakers wait until something sounds");
    harness.state_mut().editor_mut().player_mut().unwrap().slide(switch, 100.0);
    harness.run_steps(3);
    assert!(loudest(&devices.hear(800)) > 0.1);
    harness.key_press(Key::Escape);
    harness.run_steps(3);
    assert!(harness.state().editor().player().is_none());
    assert!(devices.source.borrow().is_none(), "it ends with the test");
}

#[test]
fn a_song_changes_its_note_with_the_clock() {
    let mut state = EditorState::default();
    draw_song(&mut state);
    let mut player = yuragi::features::editor::Player::start(state.diagram());
    let switch = state.diagram().shapes().iter().find(|shape| shape.chip.is_none()).unwrap().id;
    player.slide(switch, 100.0);
    let mut notes = Vec::new();
    for step in 0..120_u16 {
        player.go_on(f64::from(step) / 30.0);
        notes.extend(Tone::of(&player).iter().map(|tone| tone.hertz.round() as u32));
    }
    notes.dedup();
    assert!(notes.starts_with(&[440, 494, 587, 440]), "{notes:?}");
}
