//! The library, and a photo that is dropped and cut:
//! `cargo test --test yuragi_tests film_of_library -- --ignored`.

use egui::pos2;
use egui_kittest::kittest::Queryable as _;
use image::ImageFormat;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{Diagram, PictureSource, ShapeKind};
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;
use crate::helpers::sample_library::sample_library;
use crate::helpers::sample_picture::{sunset, wait_pictures};

fn press(film: &mut Film, label: &str) {
    let node = film.harness.get_by(|node| {
        node.role() != egui::accesskit::Role::Label
            && node.label().is_some_and(|own| own.starts_with(label))
    });
    let place = node.rect().center();
    film.go(place, 16);
    film.click();
    film.wait(14);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_library() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("library", Appearance::Light);
    let library = film.harness.state_mut().library_mut();
    for widget in sample_library().widgets.into_iter().rev() {
        library.add(&widget.name, widget.content);
        library.rename(0, &widget.name, &widget.group);
    }
    library.close_notice();
    film.harness.state_mut().editor_mut().replace(Diagram::default());
    film.wait(10);
    press(&mut film, texts.library_title);
    wait_pictures(&mut film.harness);
    film.wait(20);
    press(&mut film, "Procesos");
    film.wait(10);
    press(&mut film, texts.library_all);
    film.wait(10);
    press(&mut film, "Tres pasos");
    film.wait(50);
    press(&mut film, texts.library_replay);
    film.wait(40);
    press(&mut film, texts.common_close);
    press(&mut film, "Foco con");
    press(&mut film, "Interruptor");
    film.wait(16);
    press(&mut film, texts.library_use);
    film.wait(24);

    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("sea.jpg");
    std::fs::write(&path, sunset(1200, 800, ImageFormat::Jpeg)).unwrap();
    let ctx = film.harness.ctx.clone();
    let editor = film.harness.state_mut().editor_mut();
    let below = editor.diagram().bounds().map(|bounds| bounds.center_bottom()).unwrap();
    let place = pos2(below.x, below.y + 180.0);
    editor.arrivals.bring(&ctx, PictureSource::File(path), Some(place));
    wait_pictures(&mut film.harness);
    film.wait(24);
    let id = film.harness.state().editor().selection().single().unwrap();
    for cut in [ShapeKind::Ellipse, ShapeKind::Diamond, ShapeKind::Picture] {
        film.harness.state_mut().editor_mut().set_cut(id, cut);
        film.wait(32);
    }
}
