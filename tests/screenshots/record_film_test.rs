//! Yuragi records itself:
//! `cargo test --release --test yuragi_tests film_of_recording -- --ignored`.

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::channel;
use std::time::Instant;

use egui::{ColorImage, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::platform::Chosen;
use yuragi::core::video::{Recorder, Taped, Ticket, VideoQuality};
use yuragi::features::editor::{RecordDesk, StoryKind};
use yuragi::features::settings::{Appearance, Motion};

use crate::helpers::Scene;
use crate::helpers::fake_files::FakeFiles;
use crate::helpers::fake_sound::FakeSound;
use crate::helpers::film::Film;
use crate::helpers::sample_recording::take_photos;

fn press(film: &mut Film, label: &str) {
    let place = film.harness.get_by_label(label).rect().center();
    film.go(place, 16);
    film.click();
    film.wait(30);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_recording() {
    let texts = AppLanguage::Spanish.texts();
    let files = FakeFiles::default();
    files.will_choose(Chosen::File("build/films/recorded.mp4".into()));
    let sound = FakeSound::default();
    let mut film = Film::with("recording", |size| {
        let (language, motion) = (AppLanguage::Spanish, Motion::Full);
        let scene =
            Scene { size, appearance: Appearance::Light, language, motion, ..Scene::default() };
        let mut harness = scene.open_files(files);
        harness.get_by_label(texts.welcome_start).focus();
        harness.key_press(egui::Key::Enter);
        harness.run_steps(20);
        harness
    });
    *film.harness.state_mut().recording_mut() = RecordDesk::new(Box::new(sound.clone()));
    let editor = film.harness.state_mut().editor_mut();
    editor.add_story(StoryKind::Bubble, pos2(0.0, 0.0));
    editor.select([]);
    editor.fit_all();
    film.wait(40);
    press(&mut film, texts.record_title);
    press(&mut film, texts.record_canvas);
    press(&mut film, texts.video_start);
    film.wait(75);
    press(&mut film, texts.editor_test);
    for step in 0..120_u8 {
        let loud = if step % 30 < 18 { 0.45 } else { 0.02 };
        sound.voice.borrow_mut().extend([loud; 260]);
        film.wait(1);
        take_photos(&mut film.harness);
    }
    press(&mut film, texts.record_pause);
    press(&mut film, texts.record_go_on);
    press(&mut film, texts.record_stop);
    film.wait(50);
}

/// How long the computer takes with the largest picture, with something that
/// moves in all of it.
#[test]
#[ignore = "it measures, and only says something in release"]
fn a_large_window_is_recorded_as_it_happens() {
    let folder = tempfile::tempdir().unwrap();
    let (taped, told) = channel();
    let row = Arc::new(AtomicUsize::new(0));
    let images: Vec<_> = (0..8_usize)
        .map(|shift| {
            let bytes = (0..2560 * 1440_usize).flat_map(|index| {
                let (x, y) = (index % 2560 + shift * 9, index / 2560);
                [(x / 8) as u8, (y / 6) as u8, ((x + y) / 10) as u8, 255]
            });
            let bytes: Vec<u8> = bytes.collect();
            Arc::new(ColorImage::from_rgba_unmultiplied([2560, 1440], &bytes))
        })
        .collect();
    for picture in 0..90_u32 {
        let image = Arc::clone(&images[picture as usize % images.len()]);
        let ticket = Ticket::take(&row, 100).unwrap();
        let time = f64::from(picture) / 30.0;
        taped.send(Taped::Picture { image, part: None, time, ticket }).unwrap();
    }
    taped.send(Taped::End { time: 3.0 }).unwrap();
    let start = Instant::now();
    Recorder::run(&folder.path().join("large.mp4"), VideoQuality::Good, &told).unwrap();
    let took = start.elapsed().as_secs_f32();
    println!("three seconds took {took} s");
    assert!(took < 3.0, "{took}");
}
