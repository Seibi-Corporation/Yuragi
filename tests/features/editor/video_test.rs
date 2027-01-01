//! The video of the timeline.

use std::path::Path;
use std::time::Instant;

use egui::{Color32, Mesh, Rect, Shape, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use openh264::decoder::Decoder;
use openh264::formats::YUVSource as _;
use yuragi::core::errors::Failure;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::{YuragiSwatch, YuragiTheme};
use yuragi::core::video::{Raster, VideoQuality, VideoSize};
use yuragi::features::editor::{
    Diagram, EditorState, Example, ExportLooks, FilmCamera, FilmOrder, Recipe, ShapeKind, Skin,
    SoundReader, Texture, TrickKind, VideoProgress,
};

use crate::helpers::Scene;
use crate::helpers::fake_files::FakeFiles;
use crate::helpers::sample_video::start_video;

const SMALL: VideoSize = VideoSize { width: 320, height: 180, rate: 30 };

/// A lever that the timeline uses, and a box that jumps.
fn film(seconds: f32) -> Diagram {
    let mut state = EditorState::default();
    state.use_widget(&Example::Lever.content(AppLanguage::Spanish.texts()));
    let id = state.add_shape(ShapeKind::Rounded, pos2(320.0, 60.0));
    state.start_text(id, Some("Yuragi".to_owned()));
    state.finish_text(0.0);
    state.set_swatch(YuragiSwatch::Blue);
    state.set_texture(Some(Texture::new(Skin::Wood)));
    state.select([id]);
    state.add_to_film();
    state.go_to(0.2);
    state.add_clip(Recipe::Trick(TrickKind::Confetti));
    let stick = state.diagram().shapes()[0].id;
    state.select([stick]);
    state.add_to_film();
    state.go_to(0.1);
    state.add_clip(Recipe::Use);
    state.set_film_seconds(seconds);
    state.diagram().clone()
}

fn order(size: VideoSize, seconds: f32) -> FilmOrder {
    let texts = AppLanguage::Spanish.texts();
    FilmOrder {
        diagram: film(seconds),
        looks: ExportLooks { theme: YuragiTheme::Light, texts, pack: None, logos: None },
        size,
        scale: f32::from(size.height) / 720.0,
        quality: VideoQuality::Good,
        is_gif: false,
    }
}

#[test]
#[ignore = "it makes a large video, to look at it"]
fn film_of_a_video() {
    std::fs::create_dir_all("build/films").unwrap();
    for quality in VideoQuality::ALL {
        let order = FilmOrder { quality, ..order(VideoSize::FULL, 4.0) };
        let path = format!("build/films/video_{quality:?}.mp4");
        let start = Instant::now();
        FilmCamera::write(&order, Path::new(&path), &VideoProgress::default(), || {}).unwrap();
        println!("{quality:?}: {:?}", start.elapsed());
    }
}

/// The box with this name, without its size and its name.
fn inside<'a>(bytes: &'a [u8], names: &[&str]) -> &'a [u8] {
    let Some((name, rest)) = names.split_first() else { return bytes };
    let mut left = bytes;
    while left.len() >= 8 {
        let size = u32::from_be_bytes(left[..4].try_into().unwrap()) as usize;
        let is_long = size == 1;
        let long = || u64::from_be_bytes(left[8..16].try_into().unwrap()) as usize;
        let size = if is_long { long() } else { size };
        if &left[4..8] == name.as_bytes() {
            return inside(&left[if is_long { 16 } else { 8 }..size], rest);
        }
        left = &left[size..];
    }
    panic!("there is no {name}");
}

fn numbers(bytes: &[u8]) -> Vec<u32> {
    bytes.as_chunks::<4>().0.iter().map(|one| u32::from_be_bytes(*one)).collect()
}

#[test]
fn the_file_has_all_the_pictures_and_the_sound() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("lever.mp4");
    let progress = VideoProgress::default();
    let order = order(SMALL, 0.8);
    FilmCamera::write(&order, &path, &progress, || {}).unwrap();
    assert!((progress.part() - 1.0).abs() < f32::EPSILON);
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1, "nothing else is left");

    // The first track are the pictures: each one is where the file says.
    let file = std::fs::read(&path).unwrap();
    let table = inside(&file, &["moov", "trak", "mdia", "minf", "stbl"]);
    let sizes = numbers(&inside(table, &["stsz"])[12..]);
    let places = &inside(table, &["co64"])[8..];
    let places = places.as_chunks::<8>().0.iter().map(|one| u64::from_be_bytes(*one));
    assert_eq!(sizes.len(), 24);
    let about = inside(table, &["stsd"]);
    let start = about.windows(4).position(|name| name == b"avcC").unwrap() + 4;
    let about = &about[start..];
    let first = usize::from(u16::from_be_bytes([about[6], about[7]]));
    let second = &about[8 + first + 1..];
    let size = usize::from(u16::from_be_bytes([second[0], second[1]]));
    let mark = [0, 0, 0, 1];
    let mut stream = [&mark[..], &about[8..8 + first], &mark, &second[2..2 + size]].concat();
    let mut decoder = Decoder::new().unwrap();
    let mut lights = Vec::new();
    for (place, size) in places.zip(sizes) {
        let mut piece = &file[place as usize..][..size as usize];
        while !piece.is_empty() {
            let size = u32::from_be_bytes(piece[..4].try_into().unwrap()) as usize;
            stream.extend(mark);
            stream.extend(&piece[4..4 + size]);
            piece = &piece[4 + size..];
        }
        if let Some(picture) = decoder.decode(&stream).unwrap() {
            assert_eq!(picture.dimensions(), (320, 180));
            lights.push(picture.y().to_vec());
        }
        stream.clear();
    }
    assert!(lights.len() >= 23, "{} pictures", lights.len());
    assert_ne!(lights.first(), lights.last(), "it moves");

    // The lever sounds when the timeline uses it.
    let sound = SoundReader::file(&path).unwrap();
    assert!((sound.seconds() - 0.8).abs() < 0.1, "{} s", sound.seconds());
    let loud = |from, to| sound.peak(from, to).into_iter().fold(0.0, |a: f32, b| a.max(b.abs()));
    assert!(loud(0.0, 0.05) < 0.02, "it starts in silence");
    assert!(loud(0.1, 0.4) > 0.05, "{} at the lever", loud(0.1, 0.4));
}

#[test]
fn the_same_timeline_gives_the_same_pictures() {
    let order = order(SMALL, 0.5);
    let [mut one, mut two] = [FilmCamera::new(&order), FilmCamera::new(&order)];
    for _ in 0..8 {
        let (pixels, sound) = one.next_picture();
        let (pixels, sound) = (pixels.to_vec(), sound);
        assert_eq!((pixels.as_slice(), sound), two.next_picture());
        let colors: std::collections::HashSet<_> = pixels.iter().collect();
        assert!(colors.len() > 50, "the textures and the words are there");
    }
}

#[test]
fn who_leaves_it_leaves_nothing_behind() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("lever.mp4");
    let progress = VideoProgress::default();
    FilmCamera::write(&order(SMALL, 0.5), &path, &progress, || {
        if progress.part() > 0.3 {
            progress.leave();
        }
    })
    .unwrap();
    assert!(progress.part() < 0.6);
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);

    let nowhere = folder.path().join("nowhere").join("lever.mp4");
    let progress = VideoProgress::default();
    let made = FilmCamera::write(&order(SMALL, 0.5), &nowhere, &progress, || {});
    assert_eq!(made, Err(Failure::Storage));
}

#[test]
fn two_triangles_side_by_side_never_paint_a_pixel_twice() {
    let ctx = egui::Context::default();
    let half = Color32::from_rgba_unmultiplied(255, 255, 255, 128);
    let mut mesh = Mesh::default();
    // A square with a middle that is nowhere special.
    for place in [(3.2, 4.7), (56.4, 4.1), (50.9, 41.3), (7.7, 44.8), (21.37, 19.91)] {
        mesh.colored_vertex(pos2(place.0, place.1), half);
    }
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
        mesh.add_triangle(a, b, 4);
    }
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(64.0, 48.0))),
        ..Default::default()
    };
    let mut made = ctx.run_ui(input, |ui| {
        ui.painter().rect_filled(ui.max_rect(), 0.0, Color32::BLACK);
        ui.painter().add(Shape::mesh(mesh.clone()));
    });
    let mut raster = Raster::new([64, 48]);
    let meshes = ctx.tessellate(made.shapes, 1.0);
    raster.paint(&mut made.textures_delta, &meshes, 1.0);
    let lights: std::collections::HashSet<_> = raster.pixels().iter().map(|one| one.r()).collect();
    assert_eq!(lights, [0, 128].into(), "all of it, once");
}

#[test]
fn it_is_asked_for_with_the_keyboard_and_goes_to_the_file() {
    let files = FakeFiles::default();
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("short.mp4");
    files.will_choose_file(path.to_str().unwrap());
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_files(files.clone());
    harness.get_by_label(texts.welcome_start).click();
    harness.run();
    let keys = (egui::Modifiers::COMMAND, egui::Key::E);
    harness.key_press_modifiers(keys.0, keys.1);
    harness.run();
    assert!(harness.query_by_label(texts.video_empty).is_some(), "there is nothing yet");
    harness.key_press(egui::Key::Escape);
    harness.run();
    harness.state_mut().editor_mut().add_shape(ShapeKind::Ellipse, pos2(0.0, 0.0));
    harness.state_mut().editor_mut().set_film_seconds(0.04);
    harness.key_press_modifiers(keys.0, keys.1);
    harness.run();
    harness.get_by_label(texts.video_best).click();
    harness.run();
    harness.get_by_label(texts.video_start).click();
    let start = Instant::now();
    while harness.query_by_label(&texts.video_done("short.mp4")).is_none() {
        harness.step();
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert!(start.elapsed().as_secs() < 120, "it never ends");
    }
    assert_eq!(*files.proposed.borrow(), [texts.video_save_name]);
    assert!(path.exists());
}

#[test]
fn the_person_goes_on_while_it_is_made_and_can_cancel_it() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene::default().open_film();
    let video = start_video(&mut harness, 42);
    harness.run_steps(5);
    assert!(harness.query_by_label(&texts.video_told("42 %")).is_some());
    // It is still there with another diagram, and no other can start.
    harness.state_mut().editor_mut().replace(Diagram::default());
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::E);
    harness.run_steps(5);
    assert!(harness.query_by_label(texts.video_start).is_none());
    harness.get_by_label(texts.common_cancel).click();
    harness.run_steps(3);
    assert!(video.progress.is_left());
    assert!(harness.query_by_label(&texts.video_told("42 %")).is_none());

    let video = start_video(&mut harness, 99);
    video.answer.send(Err(Failure::VideoFailed)).unwrap();
    harness.run_steps(30);
    assert!(harness.query_by_label(texts.error_video_failed).is_some());
}
