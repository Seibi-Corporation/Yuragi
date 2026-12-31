//! Computing, told with movement:
//! `cargo test --test yuragi_tests film_of_stories -- --ignored`.

use egui::pos2;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{Diagram, Example, ShapeKind, Story, StoryKind};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

/// Some of them at once, that start alone.
fn show(film: &mut Film, kinds: &[(StoryKind, f32)], pictures: u32) {
    let editor = film.harness.state_mut().editor_mut();
    editor.stop_test();
    editor.replace(Diagram::default());
    for (index, (kind, pace)) in kinds.iter().enumerate() {
        let place = pos2((index % 3) as f32 * 432.0, (index / 3) as f32 * 356.0);
        let id = editor.add_story(*kind, place);
        editor.set_story(id, Story { pace: *pace, repeats: true, ..Story::new(*kind) });
    }
    editor.select([]);
    editor.stage.clear();
    editor.fit_all();
    editor.start_test();
    film.wait(pictures);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_stories() {
    use StoryKind as Kind;
    let mut film = Film::new("stories", Appearance::Light);
    film.go(pos2(640.0, 700.0), 2);
    let sorting = StoryKind::SORTING.map(|kind| (kind, 2.6));
    show(&mut film, &[&sorting[..], &[(Kind::Binary, 0.9)]].concat(), 250);
    let keeping = StoryKind::KEEPING.map(|kind| (kind, 1.5));
    show(&mut film, &keeping, 250);
    let walking = [Kind::Breadth, Kind::Depth, Kind::Shortest, Kind::Calls, Kind::Network];
    let walking = walking.map(|kind| (kind, 1.3));
    show(&mut film, &[&walking[..], &[(Kind::Threads, 1.0)]].concat(), 270);

    let editor = film.harness.state_mut().editor_mut();
    editor.stop_test();
    editor.replace(Diagram::default());
    editor.use_widget(&Example::Race.content(AppLanguage::Spanish.texts()));
    editor.select([]);
    film.wait(14);
    film.harness.state_mut().editor_mut().start_test();
    film.wait(10);
    let editor = film.harness.state().editor();
    let mut shapes = editor.diagram().shapes().iter();
    let switch = shapes.find(|shape| shape.kind == ShapeKind::Switch).unwrap();
    let place = editor.camera.to_screen(switch.frame.center());
    film.go(place, 16);
    film.click();
    film.wait(300);
    film.save_sound();
}
