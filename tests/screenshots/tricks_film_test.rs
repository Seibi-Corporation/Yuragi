//! Every movement at once: `cargo test --test yuragi_tests film_of_tricks -- --ignored`.

use egui::pos2;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{Animation, Diagram, Recipe, ShapeKind};
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;

const COLUMNS: usize = 8;

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_tricks() {
    let mut film = Film::new("tricks", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let swatches =
        [YuragiSwatch::Blue, YuragiSwatch::Amber, YuragiSwatch::Green, YuragiSwatch::Vermilion];
    let kinds = [ShapeKind::Rounded, ShapeKind::Ellipse, ShapeKind::Rectangle, ShapeKind::Hexagon];
    let mut ids = Vec::new();
    for (index, recipe) in Recipe::ALL.into_iter().enumerate() {
        let place = pos2((index % COLUMNS) as f32 * 240.0, (index / COLUMNS) as f32 * 190.0);
        let id = editor.add_shape(kinds[index % kinds.len()], place);
        editor.set_swatch(swatches[(index / COLUMNS + index) % swatches.len()]);
        editor.start_text(id, Some(recipe.name(AppLanguage::Spanish.texts()).to_owned()));
        editor.finish_text(0.0);
        ids.push((id, recipe));
    }
    editor.select([]);
    editor.fit_all();
    film.wait(24);
    for (id, recipe) in &ids {
        film.harness.state_mut().editor_mut().preview(*id, Animation::new(*recipe, 2.0));
    }
    film.wait(70);
    // And how each one goes away.
    film.wait(6);
}
