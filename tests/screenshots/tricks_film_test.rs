//! Every movement, from near, and the lever of the example:
//! `cargo test --test yuragi_tests film_of_tricks -- --ignored`.

use egui::{Pos2, pos2, vec2};
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Animation, Diagram, GestureKind, Gestures, NewObject, ObjectId, ReadyNoise, Recipe, ShapeKind,
    TrickKind,
};
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;
use crate::helpers::sample_lever::draw_lever;

/// The ones of a page, in two rows.
const COLUMNS: usize = 3;
const PAGE: usize = 6;

fn show_page(film: &mut Film, recipes: &[Recipe]) {
    let swatches =
        [YuragiSwatch::Blue, YuragiSwatch::Amber, YuragiSwatch::Green, YuragiSwatch::Vermilion];
    let kinds = [ShapeKind::Rounded, ShapeKind::Ellipse, ShapeKind::Rectangle, ShapeKind::Hexagon];
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let mut ids: Vec<(ObjectId, Recipe)> = Vec::new();
    for (index, recipe) in recipes.iter().enumerate() {
        let place = pos2((index % COLUMNS) as f32 * 260.0, (index / COLUMNS) as f32 * 230.0);
        let id = editor.add_shape(kinds[index % kinds.len()], place);
        editor.set_swatch(swatches[index % swatches.len()]);
        editor.start_text(id, Some(recipe.name(AppLanguage::Spanish.texts()).to_owned()));
        editor.finish_text(0.0);
        ids.push((id, *recipe));
    }
    editor.stage.clear();
    editor.select([]);
    editor.fit_all();
    for (id, recipe) in ids {
        editor.preview(id, Animation::new(recipe, 1.4));
    }
    film.wait(50);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_tricks() {
    let mut film = Film::new("tricks", Appearance::Light);
    film.go(pos2(1240.0, 690.0), 2);
    for page in Recipe::ALL[Recipe::POSES.len()..].chunks(PAGE) {
        show_page(&mut film, page);
    }
    show_page(&mut film, &Recipe::POSES[10..16]);

    // What is done while drawing: come, drag, let go, join and leave.
    let mut gestures = Gestures::default();
    let trick = |kind| GestureKind::Recipe(Recipe::Trick(kind));
    (gestures.appear.kind, gestures.appear.seconds) = (trick(TrickKind::Draw), 0.9);
    gestures.appear.noise = Some(ReadyNoise::Pop);
    (gestures.carry.kind, gestures.carry.seconds) = (trick(TrickKind::Sparks), 0.7);
    gestures.land.kind = GestureKind::Recipe(Recipe::Bounce);
    gestures.land.noise = Some(ReadyNoise::Drop);
    (gestures.leave.kind, gestures.leave.seconds) = (trick(TrickKind::Explode), 1.0);
    gestures.leave.noise = Some(ReadyNoise::Boom);
    film.harness.state_mut().library_mut().set_gestures(gestures);
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    editor.camera.reset_zoom();
    film.wait(12);
    let mut ids = Vec::new();
    for (kind, x) in [(ShapeKind::Ellipse, 520.0), (ShapeKind::Rounded, 860.0)] {
        film.go(pos2(x, 330.0), 10);
        let editor = film.harness.state_mut().editor_mut();
        let place = editor.camera.to_diagram(pos2(x, 330.0));
        editor.add_new(&NewObject::Shape(kind), place);
        ids.push(editor.selection().single().unwrap());
        film.wait(30);
    }
    let editor = film.harness.state_mut().editor_mut();
    editor.select(ids.clone());
    editor.connect_selection();
    film.wait(24);
    let place = |film: &Film, id: ObjectId| -> Pos2 {
        let editor = film.harness.state().editor();
        let frame = editor.scene().shape(id).unwrap().frame;
        editor.camera.to_screen(frame.center() + vec2(0.0, 14.0))
    };
    let at = place(&film, ids[1]);
    film.go(at, 10);
    film.button(true);
    film.go(at + vec2(-60.0, 160.0), 45);
    film.button(false);
    film.wait(24);
    film.harness.state_mut().editor_mut().select([ids[1]]);
    film.harness.state_mut().editor_mut().delete_selection();
    film.wait(36);

    // The lever: pressed, dragged and let go, with all that it has.
    film.harness.state_mut().library_mut().set_gestures(Gestures::default());
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let lever = draw_lever(editor, None);
    editor.fit_all();
    film.wait(10);
    film.harness.state_mut().editor_mut().start_test();
    film.wait(16);
    let lever_at = |film: &Film| {
        let editor = film.harness.state().editor();
        let frame = editor.player().unwrap().diagram().shape(lever).unwrap().frame;
        editor.camera.to_screen(frame.center())
    };
    let at = lever_at(&film);
    film.go(at, 12);
    film.click();
    film.wait(34);
    let at = lever_at(&film);
    film.go(at, 4);
    film.button(true);
    film.go(at + vec2(150.0, -90.0), 60);
    film.button(false);
    film.wait(36);
    film.save_sound();
}
