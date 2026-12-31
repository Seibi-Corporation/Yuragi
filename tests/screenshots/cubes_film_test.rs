//! The blocks with energy, drawn with the brush and used:
//! `cargo test --test yuragi_tests film_of_cubes -- --ignored`.

use egui::{Key, Pos2, pos2};
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Cube, CubeBrush, CubeKind, Diagram, Example, PanelGroup, corner_of,
};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

/// The middle of a cell on the screen.
fn at(film: &Film, cell: [i32; 2]) -> Pos2 {
    let editor = film.harness.state().editor();
    editor.camera.to_screen(corner_of(cell) + Cube::size() / 2.0)
}

fn draw(film: &mut Film, kind: CubeKind, from: [i32; 2], to: [i32; 2]) {
    let editor = film.harness.state_mut().editor_mut();
    editor.leave_brush();
    editor.take_brush(CubeBrush::Put(Cube::new(kind)));
    let (from, to) = (at(film, from), at(film, to));
    film.go(from, 9);
    film.button(true);
    if from != to {
        film.go(to, 16);
    }
    film.wait(2);
    film.button(false);
    film.wait(3);
}

fn press(film: &mut Film, kind: CubeKind) {
    let editor = film.harness.state().editor();
    let shapes = editor.player().unwrap().diagram().shapes().iter();
    let mut found = shapes.filter(|shape| shape.cube.is_some_and(|cube| cube.kind == kind));
    let place = editor.camera.to_screen(found.next().unwrap().frame.center());
    film.go(place, 12);
    film.click();
}

fn clean(film: &mut Film) {
    let editor = film.harness.state_mut().editor_mut();
    editor.leave_brush();
    editor.replace(Diagram::default());
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_cubes() {
    let mut film = Film::new("cubes", Appearance::Light);
    film.go(pos2(640.0, 660.0), 2);
    clean(&mut film);
    film.harness.state_mut().editor_mut().panel = PanelGroup::Cubes;
    film.wait(12);

    // From nothing: a button, a line, and what it moves.
    draw(&mut film, CubeKind::Lever, [2, 6], [2, 6]);
    draw(&mut film, CubeKind::Dust, [3, 6], [9, 6]);
    draw(&mut film, CubeKind::Dust, [6, 5], [6, 3]);
    draw(&mut film, CubeKind::Lamp, [6, 2], [6, 2]);
    draw(&mut film, CubeKind::Lamp, [5, 3], [5, 3]);
    draw(&mut film, CubeKind::Lamp, [7, 3], [7, 3]);
    draw(&mut film, CubeKind::StickyPiston, [10, 6], [10, 6]);
    draw(&mut film, CubeKind::Planks, [11, 6], [11, 6]);
    film.key(Key::Escape, true);
    film.key(Key::Escape, false);
    film.wait(8);
    film.harness.state_mut().editor_mut().start_test();
    film.wait(10);
    for _ in 0..3 {
        press(&mut film, CubeKind::Lever);
        film.wait(18);
    }

    let machines = [
        (Example::Door, Some(CubeKind::Lever), 40),
        (Example::Clock, None, 130),
        (Example::Music, Some(CubeKind::StoneButton), 130),
        (Example::Blast, Some(CubeKind::Lever), 190),
    ];
    for (machine, starter, pictures) in machines {
        film.harness.state_mut().editor_mut().stop_test();
        clean(&mut film);
        let editor = film.harness.state_mut().editor_mut();
        editor.use_widget(&machine.content(AppLanguage::Spanish.texts()));
        editor.select([]);
        film.wait(22);
        film.harness.state_mut().editor_mut().start_test();
        film.wait(26);
        if let Some(starter) = starter {
            press(&mut film, starter);
        }
        film.wait(pictures);
        if machine == Example::Door {
            press(&mut film, CubeKind::Lever);
            film.wait(30);
        }
    }
    film.save_sound();
}
