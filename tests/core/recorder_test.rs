//! What is heard and seen now, in one video.

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::channel;

use egui::{Color32, ColorImage, Rect, pos2, vec2};
use yuragi::core::errors::Failure;
use yuragi::core::platform::SoundFormat;
use yuragi::core::video::{PictureFit, Recorder, SoundLine, Taped, Ticket, VideoQuality};
use yuragi::features::editor::SoundReader;

const MICROPHONE: SoundFormat = SoundFormat { rate: 24_000, sides: 1 };

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |most: f32, one| most.max(one.abs()))
}

#[test]
fn each_piece_of_sound_stays_in_its_moment() {
    let mut line = SoundLine::new(2);
    // Ten pieces of a tenth of a second that come a little late, as they do.
    for index in 1..=10_u8 {
        let late = f64::from(index % 3) * 0.02;
        line.add(0, &[0.5; 2400], MICROPHONE, f64::from(index) * 0.1 + late);
    }
    // And something that sounds only at the end, from the app.
    let speakers = SoundFormat { rate: 48_000, sides: 2 };
    line.add(1, &[0.25; 9600], speakers, 1.0);
    let first = line.take(0.5);
    assert_eq!(first.len(), 48_000);
    let steady = &first[9600..];
    assert!(steady.iter().all(|one| (one - 0.5).abs() < 0.01), "with no holes");
    let rest = line.take(1.0);
    assert!((peak(&rest[..19_200]) - 0.5).abs() < 0.01);
    assert!((peak(&rest[38_400..]) - 0.75).abs() < 0.01, "both are heard");
    assert!(peak(&line.take(2.0)) < f32::EPSILON, "and then there is silence");
}

#[test]
fn a_microphone_that_wakes_up_late_is_not_heard_early() {
    let mut line = SoundLine::new(1);
    line.add(0, &[0.5; 2400], MICROPHONE, 3.0);
    let all = line.take(3.0);
    let starts = all.iter().position(|one| *one > 0.4).unwrap() / 2;
    assert!((139_000..=139_300).contains(&starts), "{starts}");
}

#[test]
fn a_picture_fits_without_changing_its_shape() {
    let size = PictureFit::size([2560, 1440], 30);
    assert_eq!((size.width, size.height), (1920, 1080));
    let size = PictureFit::size([1281, 721], 30);
    assert!(size.width.is_multiple_of(2) && size.height.is_multiple_of(2));
    assert!((1280..=1282).contains(&size.width));
    // The window was made narrower while it recorded.
    let red = Color32::from_rgb(200, 0, 0);
    let mut image = ColorImage::filled([50, 100], red);
    let edge = Color32::from_rgb(9, 8, 7);
    image.pixels_mut()[0] = edge;
    let mut out = Vec::new();
    let size = PictureFit::size([200, 100], 30);
    PictureFit::fill(&image, None, size, &mut out);
    assert_eq!(out[50 * 200 + 100], red);
    assert_eq!(out[50 * 200 + 10], edge, "around it there is what it has at its edge");
    // Only a part of it.
    let mut image = ColorImage::filled([200, 100], Color32::BLACK);
    for index in 0..image.pixels().len() {
        if index % 200 >= 100 {
            image.pixels_mut()[index] = red;
        }
    }
    let part = Rect::from_min_size(pos2(100.0, 0.0), vec2(100.0, 50.0));
    PictureFit::fill(&image, Some(part), size, &mut out);
    assert!(out.iter().skip(1).all(|one| *one == red));
}

#[test]
fn a_video_lasts_what_happened_even_if_pictures_are_missing() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("now.mp4");
    let (taped, told) = channel();
    let row = Arc::new(AtomicUsize::new(0));
    for time in [0.0, 0.1, 0.9, 1.4] {
        let image = Arc::new(ColorImage::filled([64, 48], Color32::from_gray((time * 90.0) as u8)));
        let ticket = Ticket::take(&row, 9).unwrap();
        taped.send(Taped::Picture { image, part: None, time, ticket }).unwrap();
        let samples = vec![0.3; 2400];
        taped.send(Taped::Sound { ear: 0, samples, format: MICROPHONE, time: time + 0.1 }).unwrap();
    }
    taped.send(Taped::End { time: 2.0 }).unwrap();
    Recorder::run(&path, VideoQuality::Good, &told).unwrap();
    drop(told);
    assert_eq!(row.load(std::sync::atomic::Ordering::Relaxed), 0);
    let sound = SoundReader::file(&path).unwrap();
    assert!((sound.seconds() - 2.0).abs() < 0.1, "{}", sound.seconds());
    let loud = |from, to| peak(&sound.peak(from, to));
    assert!(loud(0.92, 0.98) > 0.15);
    assert!(loud(1.1, 1.3) < 0.05, "nobody spoke");
}

#[test]
fn without_pictures_there_is_no_video() {
    let folder = tempfile::tempdir().unwrap();
    let (taped, told) = channel();
    taped.send(Taped::End { time: 1.0 }).unwrap();
    let made = Recorder::run(&folder.path().join("now.mp4"), VideoQuality::Good, &told);
    assert_eq!(made, Err(Failure::VideoFailed));
}

#[test]
fn when_the_row_is_full_a_picture_is_left_out() {
    let row = Arc::new(AtomicUsize::new(0));
    let first = Ticket::take(&row, 1);
    assert!(first.is_some());
    assert!(Ticket::take(&row, 1).is_none());
    drop(first);
    assert!(Ticket::take(&row, 1).is_some());
}
