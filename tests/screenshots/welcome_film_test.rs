//! What there is to open in the first screen:
//! `cargo test --test yuragi_tests film_of_welcome -- --ignored`.

use egui::pos2;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{EditorState, StoryKind, Tech, TechKind};
use yuragi::features::settings::Motion;

use crate::helpers::Scene;
use crate::helpers::fake_files::FakeFiles;
use crate::helpers::film::Film;
use crate::helpers::sample_diagram::draw_sample;

fn files() -> FakeFiles {
    let files = FakeFiles::default();
    let mut all = Vec::new();
    let mut state = EditorState::default();
    draw_sample(&mut state);
    all.push(("Casa/Cocina.yuragi", state.diagram().clone()));
    let mut state = EditorState::default();
    for (at, (name, kind)) in [
        ("Next.js", TechKind::Framework),
        ("PostgreSQL", TechKind::Database),
        ("Redis", TechKind::Database),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 220.0 * f32::from(u8::try_from(at).unwrap());
        state.add_tech(Tech::new(name, kind), pos2(x, 0.0));
    }
    let ids: Vec<_> = state.diagram().shapes().iter().map(|shape| shape.id).collect();
    for pair in ids.windows(2) {
        state.select([pair[0], pair[1]]);
        state.connect_selection();
    }
    all.push(("Trabajo/Tienda.yuragi", state.diagram().clone()));
    let mut state = EditorState::default();
    state.add_story(StoryKind::Quick, pos2(0.0, 0.0));
    all.push(("Escuela/Ordenar.yuragi", state.diagram().clone()));
    for (name, diagram) in all {
        files.files.borrow_mut().insert(name.into(), diagram);
        files.recents.borrow_mut().push(name.into());
    }
    files
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_welcome() {
    let texts = AppLanguage::Spanish.texts();
    let language = AppLanguage::Spanish;
    let open = |size| {
        Scene { size, language, motion: Motion::Full, ..Scene::default() }.open_files(files())
    };
    let mut film = Film::with("welcome", open);
    film.wait(50);
    for (name, about) in [("Cocina", "Casa"), ("Tienda", "Trabajo")] {
        let label = texts.library_open_named(name, about);
        let place = film.harness.get_by_label(&label).rect().center();
        film.go(place, 30);
        film.wait(16);
    }
    film.click();
    film.wait(60);
    let home = film.harness.get_by_label(texts.editor_home).rect().center();
    film.go(home, 30);
    film.click();
    film.wait(30);
    let label = texts.library_open_named(texts.tales_kind_http, texts.stories_panel);
    film.harness.get_by_label(&label).scroll_to_me();
    film.wait(40);
    let place = film.harness.get_by_label(&label).rect().center();
    film.go(place, 24);
    film.wait(20);
    film.click();
    film.wait(50);
}
