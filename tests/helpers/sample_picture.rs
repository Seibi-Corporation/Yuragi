use std::io::Cursor;
use std::time::Duration;

use egui::pos2;
use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use yuragi::features::editor::{PhotoCache, Picture, PictureReader, ShapeKind};

use super::{AppHarness, Scene};

/// A sunset over the sea, drawn by the test: nobody took this photo.
pub fn sunset(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
    let image = RgbImage::from_fn(width, height, |x, y| {
        let (across, down) = (x as f32 / width as f32, y as f32 / height as f32);
        let wide = width as f32 / height as f32;
        let sun = ((across - 0.62) * wide).hypot(down - 0.42);
        let mix = |from: [f32; 3], to: [f32; 3], part: f32| {
            let part = part.clamp(0.0, 1.0);
            [0, 1, 2].map(|one| from[one] + (to[one] - from[one]) * part)
        };
        let mut color = mix([38.0, 52.0, 110.0], [250.0, 150.0, 90.0], down / 0.6);
        if sun < 0.13 {
            color = [255.0, 236.0, 180.0];
        }
        if down > 0.6 {
            let wave = (down * 160.0).sin() * 8.0;
            color = mix([200.0, 110.0, 90.0], [24.0, 34.0, 78.0], (down - 0.6) / 0.35);
            color = color.map(|one| one + wave);
        }
        let hill = 0.62 - 0.22 * (1.0 - (across - 0.2).abs() * 3.0).max(0.0);
        if down > hill && down < 0.62 {
            color = [30.0, 30.0, 62.0];
        }
        Rgb(color.map(|one| one.clamp(0.0, 255.0) as u8))
    });
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::from(image).write_to(&mut bytes, format).unwrap();
    bytes.into_inner()
}

pub fn sample_picture() -> Picture {
    PictureReader::read(sunset(480, 320, ImageFormat::Png)).unwrap()
}

/// They are read in another thread: waits until all are seen.
pub fn wait_pictures(harness: &mut AppHarness) {
    for _ in 0..400 {
        harness.step();
        if harness.state().editor().arrivals.is_empty() && PhotoCache::rests(&harness.ctx) {
            harness.run();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the pictures never came");
}

impl Scene {
    /// The same photo with three figures, and one of them selected.
    pub fn open_pictures(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        for (cut, x, text) in [
            (ShapeKind::Picture, 0.0, "Sunset"),
            (ShapeKind::Ellipse, 360.0, "Sea"),
            (ShapeKind::Diamond, 720.0, "Hill"),
        ] {
            let id = editor.add_picture(sample_picture(), pos2(x, 0.0));
            editor.set_cut(id, cut);
            editor.start_text(id, Some(text.to_owned()));
            editor.finish_text(0.0);
        }
        editor.fit_all();
        harness.run();
        wait_pictures(&mut harness);
        harness
    }
}
