//! The sections of the panel of the selection:
//! `cargo test --test yuragi_tests film_of_sections -- --ignored`.

use egui::pos2;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{DeskState, ShapeKind};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

fn press(film: &mut Film, label: &str) {
    let place = film.harness.get_by_label(label).rect().center();
    film.go(place, 22);
    film.click();
    film.wait(36);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_sections() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("sections", Appearance::Light);
    *film.harness.state_mut().desk_mut() = DeskState::default();
    let editor = film.harness.state_mut().editor_mut();
    let id = editor.add_shape(ShapeKind::Rounded, pos2(0.0, 0.0));
    editor.start_text(id, Some("Pedido".to_owned()));
    editor.finish_text(20.0);
    editor.fit_all();
    film.wait(40);
    press(&mut film, texts.desk_part_place);
    press(&mut film, texts.desk_part_look);
    press(&mut film, texts.desk_part_life);
    film.wait(30);
    press(&mut film, texts.desk_part_life);
    press(&mut film, texts.desk_part_reuse);
    film.wait(20);
}
