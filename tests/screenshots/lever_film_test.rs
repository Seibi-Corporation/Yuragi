//! The textures, and the lever of the examples:
//! `cargo test --test yuragi_tests film_of_textures -- --ignored`.

use egui::{pos2, vec2};
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Animation, Diagram, Example, Recipe, ShapeKind, Skin, Texture, TrickKind,
};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

const COLUMNS: usize = 6;

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_textures() {
    let mut film = Film::new("textures", Appearance::Light);
    let texts = AppLanguage::Spanish.texts();
    film.go(pos2(640.0, 660.0), 2);

    // A figure goes from one texture to the next.
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let kinds = [ShapeKind::Rounded, ShapeKind::Ellipse, ShapeKind::Hexagon];
    let ids = Skin::ALL.map(|skin| {
        let index = editor.diagram().shapes().len();
        let place = vec2((index % COLUMNS) as f32 * 190.0, (index / COLUMNS) as f32 * 130.0);
        let id = editor.add_shape(kinds[index % kinds.len()], place.to_pos2());
        editor.start_text(id, Some(skin.name(texts).to_owned()));
        editor.finish_text(0.0);
        if skin.is_tinted() {
            editor.set_swatch(YuragiSwatch::Blue);
        }
        id
    });
    editor.select([]);
    editor.stage.clear();
    editor.fit_all();
    film.wait(14);
    for (id, skin) in ids.into_iter().zip(Skin::ALL) {
        let editor = film.harness.state_mut().editor_mut();
        editor.select([id]);
        editor.set_texture(Some(Texture::new(skin)));
        editor.select([]);
        editor.preview(id, Animation::new(Recipe::Pop, 0.5));
        film.wait(4);
    }
    film.wait(40);
    let last = ids[ids.len() - 1];
    let editor = film.harness.state_mut().editor_mut();
    editor.preview(ids[0], Animation::new(Recipe::Trick(TrickKind::Explode), 1.2));
    editor.preview(last, Animation::new(Recipe::Trick(TrickKind::Explode), 1.2));
    film.wait(45);

    // The lever: from one side to the other, and dragged.
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    editor.use_widget(&Example::Lever.content(AppLanguage::Spanish.texts()));
    editor.select([]);
    editor.stage.clear();
    let ids: Vec<_> = editor.diagram().shapes().iter().map(|shape| shape.id).collect();
    editor.fit_all();
    let middle = editor.camera.view().center();
    editor.camera.zoom_by(2.4, middle);
    film.wait(16);
    film.harness.state_mut().editor_mut().start_test();
    film.wait(12);
    let place = |film: &Film, part: usize| {
        let editor = film.harness.state().editor();
        let frame = editor.player().unwrap().diagram().shape(ids[part]).unwrap().frame;
        editor.camera.to_screen(frame.center())
    };
    for _ in 0..3 {
        let at = place(&film, 1);
        film.go(at, 12);
        film.click();
        film.wait(18);
    }
    let at = place(&film, 3);
    film.go(at, 10);
    film.button(true);
    film.go(at + vec2(260.0, -90.0), 22);
    film.go(at + vec2(-220.0, 30.0), 30);
    film.button(false);
    film.wait(36);
    film.save_sound();
}
