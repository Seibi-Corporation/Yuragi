//! Servers, databases and frameworks, and the cards of technologies:
//! `cargo test --test yuragi_tests film_of_techs -- --ignored`.

use egui::pos2;
use yuragi::features::editor::{
    Diagram, FileLogoRepository, Label, PackShelf, Story, StoryKind, TECHS, TaleKind, Tech,
    TechKind,
};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

fn show(film: &mut Film, kinds: &[StoryKind], pace: f32, pictures: u32) {
    let editor = film.harness.state_mut().editor_mut();
    editor.stop_test();
    editor.replace(Diagram::default());
    for (index, kind) in kinds.iter().enumerate() {
        let place = pos2((index % 3) as f32 * 432.0, (index / 3) as f32 * 356.0);
        let id = editor.add_story(*kind, place);
        editor.set_story(id, Story { pace, repeats: true, ..Story::new(*kind) });
    }
    play(film, pictures);
}

fn play(film: &mut Film, pictures: u32) {
    let editor = film.harness.state_mut().editor_mut();
    editor.select([]);
    editor.stage.clear();
    editor.fit_all();
    editor.start_test();
    film.wait(pictures);
}

/// A small system: things with their drawing, and technologies with their logo.
fn system(film: &mut Film) {
    let editor = film.harness.state_mut().editor_mut();
    editor.stop_test();
    editor.replace(Diagram::default());
    let card = |name: &str| {
        let (_, kind, _) = TECHS.iter().find(|(one, ..)| *one == name).unwrap();
        Tech::new(name, *kind)
    };
    let cards = [
        (Tech::thing("Usuarios", Label::Users), pos2(0.0, 190.0)),
        (Tech::thing("Firewall", Label::Firewall), pos2(250.0, 190.0)),
        (Tech::thing("Balanceador", Label::Balancer), pos2(500.0, 190.0)),
        (Tech::thing("Servidor 1", Label::Server), pos2(750.0, 0.0)),
        (Tech::thing("Servidor 2", Label::Server), pos2(750.0, 380.0)),
        (card("Node.js"), pos2(1000.0, 0.0)),
        (card("FastAPI"), pos2(1000.0, 380.0)),
        (Tech::thing("Base de datos", Label::Database), pos2(1250.0, 190.0)),
        (card("SQLite"), pos2(1500.0, 190.0)),
    ];
    let ids = cards.map(|(tech, place)| editor.add_tech(tech, place));
    for (from, to) in [(0, 1), (1, 2), (2, 3), (2, 4), (3, 5), (4, 6), (5, 7), (6, 7), (7, 8)] {
        editor.select([ids[from], ids[to]]);
        editor.connect_selection();
    }
    play(film, 170);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_techs() {
    use StoryKind as Kind;
    let mut film = Film::new("techs", Appearance::Light);
    // With the logos of who makes the video, when they have some.
    if let Some(path) = std::env::var_os("YURAGI_LOGOS") {
        let repository = FileLogoRepository::new(Some(path.into()));
        film.harness.state_mut().library_mut().logos = PackShelf::load(Box::new(repository));
    }
    film.go(pos2(640.0, 712.0), 2);
    let solving =
        [Kind::Hanoi, Kind::Queens, Kind::Sieve, Kind::Flood, Kind::Radix, Kind::Spanning];
    show(&mut film, &solving, 2.0, 220);
    let tales = |kinds: &[TaleKind]| kinds.iter().copied().map(Kind::Tale).collect::<Vec<_>>();
    show(&mut film, &tales(&TaleKind::WEB), 0.9, 240);
    show(&mut film, &tales(&TaleKind::SERVERS), 0.9, 240);
    let data = [vec![Kind::Index, Kind::Join], tales(&TaleKind::DATA)].concat();
    show(&mut film, &data, 0.9, 200);
    show(&mut film, &tales(&TaleKind::FRAMEWORKS), 0.9, 200);
    system(&mut film);

    let editor = film.harness.state_mut().editor_mut();
    editor.stop_test();
    editor.replace(Diagram::default());
    let some = TechKind::ALL
        .into_iter()
        .flat_map(|kind| TECHS.iter().filter(move |(_, one, _)| *one == kind).take(6));
    for (index, (name, kind, _)) in some.enumerate() {
        let place = pos2((index % 11) as f32 * 150.0, (index / 11) as f32 * 150.0);
        editor.add_tech(Tech::new(name, *kind), place);
    }
    play(&mut film, 150);
    film.save_sound();
}
