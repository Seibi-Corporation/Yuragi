//! The blocks, as a person would put them together:
//! `cargo test --test yuragi_tests film_of_blocks -- --ignored`.

use egui::{Rect, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::ShapeKind;
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_blocks() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("blocks", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    let mut add = |kind, x: f32, y: f32, size, swatch, text: &str| {
        let id = editor.add_shape(kind, pos2(x, y));
        editor.set_frame(id, Rect::from_center_size(pos2(x, y), size));
        editor.set_swatch(swatch);
        editor.start_text(id, Some(text.to_owned()));
        editor.finish_text(0.0);
        id
    };
    let ball = add(ShapeKind::Ellipse, 120.0, 180.0, vec2(96.0, 96.0), YuragiSwatch::Blue, "Hola");
    add(ShapeKind::Lamp, 330.0, 400.0, vec2(64.0, 64.0), YuragiSwatch::Amber, "Foco");
    editor.select([ball]);
    editor.toggle_blocks();
    film.wait(24);
    let table = pos2(1030.0, 250.0);
    let mut end = table;
    for name in [
        texts.editor_pressed,
        texts.blocks_repeat,
        texts.blocks_move,
        texts.blocks_paint,
        texts.blocks_turn_on,
    ] {
        let label = texts.blocks_add(name);
        film.harness.get_by_label(&label).scroll_to_me();
        film.wait(6);
        let from = film.harness.get_by_label(&label).rect().left_center();
        film.go(from + vec2(20.0, 0.0), 12);
        film.button(true);
        film.go(end + vec2(20.0, 0.0), 24);
        film.wait(8);
        film.button(false);
        film.wait(16);
        end = next_place(&film);
    }
    film.harness.key_press(egui::Key::F5);
    film.wait(12);
    let editor = film.harness.state().editor();
    let place = editor.camera.to_screen(editor.diagram().shape(ball).unwrap().frame.center());
    film.go(place, 20);
    film.click();
    film.wait(110);
}

/// Inside the piece that repeats, or under everything.
fn next_place(film: &Film) -> egui::Pos2 {
    let editor = film.harness.state().editor();
    let script = &editor.diagram().scripts()[0];
    let mut last = script.id;
    script.visit(&mut |block| last = block.id);
    let id = egui::Id::unique(("yuragi_object", last.0)).with("piece");
    let rect = film.harness.ctx.read_response(id).unwrap().rect;
    let count = {
        let mut count = 0;
        script.visit(&mut |_| count += 1);
        count
    };
    match count {
        // The first one goes in.
        1 => rect.left_bottom() + vec2(14.0, 6.0),
        // And the last one goes out.
        3 => rect.left_bottom() + vec2(-14.0, 40.0),
        _ => rect.left_bottom() + vec2(0.0, 4.0),
    }
}
