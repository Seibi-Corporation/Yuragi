//! What each tool does, as a very small film.

use egui::{Color32, Pos2, RawInput, Rect, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::shortcuts::YuragiAction;
use yuragi::core::theme::{YuragiColors, YuragiTheme, YuragiTypography};
use yuragi::core::video::Raster;
use yuragi::features::editor::{DEMO_SIZE, DemoPainter, ShapeKind, about, demo};
use yuragi::features::settings::Motion;

use crate::helpers::Scene;

fn pictured() -> impl Iterator<Item = YuragiAction> {
    YuragiAction::ALL.into_iter().filter(|action| demo(*action, 0.0).is_some())
}

/// Paints all of them at this moment, without a window.
fn sheet(theme: YuragiTheme, time: f32) -> (Vec<Color32>, [usize; 2]) {
    let size = [1080, 860];
    let ctx = egui::Context::default();
    YuragiTypography::install(&ctx);
    theme.apply(&ctx);
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32));
    let input = RawInput { screen_rect: Some(screen), ..RawInput::default() };
    let mut made = ctx.run_ui(input, |ui| {
        ui.painter().rect_filled(screen, 0.0, YuragiColors::for_theme(theme).surface);
        for (index, action) in pictured().enumerate() {
            let place = pos2((index % 5) as f32 * 214.0 + 8.0, (index / 5) as f32 * 118.0 + 8.0);
            let area = Rect::from_min_size(place, vec2(DEMO_SIZE[0], DEMO_SIZE[1]));
            DemoPainter::paint(ui.painter(), area, action, time);
        }
    });
    let mut raster = Raster::new(size);
    let meshes = ctx.tessellate(made.shapes, 1.0);
    raster.paint(&mut made.textures_delta, &meshes, 1.0);
    (raster.pixels().to_vec(), size)
}

#[test]
#[ignore = "it only makes the pictures, to look at them"]
fn film_of_demos() {
    std::fs::create_dir_all("build/films/demos").unwrap();
    for theme in [YuragiTheme::Light, YuragiTheme::Dark] {
        for part in 0..=4 {
            let (pixels, [width, height]) = sheet(theme, part as f32 / 4.0);
            let bytes: Vec<u8> = pixels.iter().flat_map(|pixel| pixel.to_array()).collect();
            let path = format!("build/films/demos/{theme:?}_{part}.png");
            let color = image::ColorType::Rgba8;
            image::save_buffer(path, &bytes, width as u32, height as u32, color).unwrap();
        }
    }
}

#[test]
fn each_one_moves_and_stays_in_its_place() {
    let room = Rect::from_min_size(Pos2::ZERO, vec2(DEMO_SIZE[0], DEMO_SIZE[1]));
    for action in pictured() {
        assert_ne!(demo(action, 0.0), demo(action, 1.0), "{action:?} does nothing");
        for step in 0..=20 {
            let time = step as f32 / 20.0;
            for one in demo(action, time).unwrap() {
                assert!((0.0..=1.0).contains(&one.opacity), "{action:?} at {time}");
                // From closer a figure goes out of the picture, and a new sheet comes in.
                let is_near =
                    matches!(action, YuragiAction::Fit | YuragiAction::ZoomIn | YuragiAction::New);
                let is_seen = one.opacity > 0.05;
                assert!(
                    is_near || !is_seen || room.expand(1.0).contains_rect(one.rect()),
                    "{action:?} at {time}: {one:?}"
                );
            }
        }
    }
}

#[test]
fn what_has_a_film_has_its_words_too() {
    for language in AppLanguage::ALL {
        let texts = language.texts();
        for action in YuragiAction::ALL {
            let is_said = about(action, texts).is_some();
            assert!(!is_said || demo(action, 0.0).is_some(), "{action:?} has only words");
        }
    }
}

#[test]
fn the_help_of_a_tool_says_what_it_does_and_then_rests() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_sample();
    harness.state_mut().editor_mut().add_shape(ShapeKind::Ellipse, pos2(0.0, 0.0));
    let button = harness.get_by_label(texts.editor_duplicate).rect().center();
    harness.hover_at(button);
    harness.run_steps(40);
    assert!(harness.query_by_label(texts.learn_about_duplicate).is_some());
    // Two times, and it is still: nothing moves for more than five seconds.
    harness.run_steps(30 * 6);
    let one = harness.render().unwrap();
    harness.run_steps(8);
    assert_eq!(one, harness.render().unwrap());
}

#[test]
fn a_tool_that_is_off_says_what_it_does_too() {
    let texts = AppLanguage::English.texts();
    let mut harness = Scene { motion: Motion::Full, ..Scene::default() }.open_editor();
    let button = harness.get_by_label(texts.editor_duplicate).rect().center();
    harness.hover_at(button);
    harness.run_steps(40);
    assert!(harness.query_by_label(texts.learn_about_duplicate).is_some());
}
