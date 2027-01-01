//! Yuragi in a video while it is used.

use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{RecordStage, SoundReader, Voicing};

use crate::helpers::fake_sound::FakeSound;
use crate::helpers::sample_recording::{go_on, recording};
use crate::helpers::{AppHarness, Scene};

fn stage(harness: &AppHarness) -> RecordStage {
    harness.state().recording().stage(harness.ctx.input(|input| input.time))
}

/// Opens the window with the keys and starts.
fn start(sound: &FakeSound, path: &std::path::Path) -> AppHarness {
    let scene = Scene { language: AppLanguage::Spanish, ..Scene::default() };
    let mut harness = recording(scene, sound, path);
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::R);
    harness.run();
    harness.get_by_label("Elegir dónde guardarlo").click();
    harness.step();
    harness.step();
    harness
}

#[test]
fn it_records_what_happens_and_the_voice() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("clase.mp4");
    let sound = FakeSound::default();
    let mut harness = start(&sound, &path);
    harness.step();
    assert!(harness.query_by_label_contains("Se graba en").is_some());
    assert!(!*sound.listens.borrow(), "nobody listens before it begins");
    // Three seconds of the app, that are not the ones of a clock.
    harness.run_steps(95);
    assert_eq!(stage(&harness), RecordStage::Live);
    assert!(*sound.listens.borrow());
    for _ in 0..10 {
        sound.voice.borrow_mut().extend([0.4; 400]);
        go_on(&mut harness, 3);
    }
    assert!(harness.state().recording().level().unwrap() > 0.1);
    assert!(harness.query_by_label("Qué tan fuerte se te oye").is_some());
    harness.get_by_label("Pausar").click();
    go_on(&mut harness, 3);
    assert_eq!(stage(&harness), RecordStage::Resting);
    let rested = harness.state().recording().seconds();
    go_on(&mut harness, 10);
    assert!((harness.state().recording().seconds() - rested).abs() < f32::EPSILON);
    harness.get_by_label("Seguir").click();
    go_on(&mut harness, 6);
    let seconds = harness.state().recording().seconds();
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::R);
    for _ in 0..300 {
        go_on(&mut harness, 1);
        if stage(&harness) == RecordStage::Nothing {
            break;
        }
    }
    assert!(!*sound.listens.borrow(), "the microphone closes with it");
    harness.run();
    assert!(harness.query_by_label_contains("clase.mp4 está listo").is_some());
    let heard = SoundReader::file(&path).unwrap();
    assert!((heard.seconds() - seconds).abs() < 0.4, "{} and {seconds}", heard.seconds());
}

#[test]
fn it_can_be_left_before_it_begins() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("clase.mp4");
    let sound = FakeSound::default();
    let mut harness = start(&sound, &path);
    harness.step();
    harness.get_by_label("Cancelar").click();
    harness.run();
    assert_eq!(stage(&harness), RecordStage::Nothing);
    assert!(!path.exists());
}

#[test]
fn without_a_microphone_it_says_so_and_nothing_is_left() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("clase.mp4");
    let sound = FakeSound { broken: true, ..FakeSound::default() };
    let mut harness = start(&sound, &path);
    harness.run_steps(95);
    harness.run();
    assert_eq!(stage(&harness), RecordStage::Nothing);
    let failure = yuragi::core::errors::Failure::NoMicrophone;
    let words = failure.message(AppLanguage::Spanish.texts());
    assert!(harness.query_by_label_contains(words).is_some());
    // And without a voice it does record.
    assert_eq!(harness.state().recording().voicing, Voicing::Usual);
}

#[test]
fn it_goes_on_in_the_other_screens() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("clase.mp4");
    let mut harness = start(&FakeSound::default(), &path);
    harness.run_steps(95);
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::L);
    go_on(&mut harness, 4);
    assert!(harness.query_by_label("Grabando").is_some());
    harness.get_by_label("Terminar").click();
    go_on(&mut harness, 2);
    assert_ne!(stage(&harness), RecordStage::Live);
}
