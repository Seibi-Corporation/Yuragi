//! Gates that work: `cargo test --test yuragi_tests film_of_logic -- --ignored`.

use egui::{Pos2, pos2};
use yuragi::features::editor::{
    Chip, ChipKind, Diagram, EditorState, End, Flow, ObjectId, PanelGroup, ShapeKind,
};
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;
use crate::helpers::sample_logic::{draw_adder, draw_gates, draw_lights, draw_parts, gate, wire};

fn place(film: &Film, id: ObjectId) -> Pos2 {
    let editor = film.harness.state().editor();
    editor.camera.to_screen(editor.diagram().shape(id).unwrap().frame.center())
}

fn pin(film: &Film, end: End) -> Pos2 {
    let editor = film.harness.state().editor();
    let shape = editor.diagram().shape(end.shape).unwrap();
    editor.camera.to_screen(shape.pin(end.pin).unwrap().place(shape.frame))
}

/// Joins two parts with the pointer, from pin to pin.
fn join(film: &mut Film, from: ObjectId, to: ObjectId) {
    let editor = film.harness.state_mut().editor_mut();
    editor.select([from]);
    let ends = [editor.end_on(from, Flow::Out), editor.end_on(to, Flow::In)];
    film.wait(3);
    let [start, end] = ends.map(|end| pin(film, end));
    film.go(start, 12);
    film.button(true);
    film.go(end, 18);
    film.button(false);
    film.wait(6);
}

fn fresh(film: &mut Film) -> &mut EditorState {
    let editor = film.harness.state_mut().editor_mut();
    editor.stop_test();
    editor.replace(Diagram::default());
    editor.panel = PanelGroup::Logic;
    editor
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_memory() {
    let mut film = Film::new("memory", Appearance::Light);
    let editor = fresh(&mut film);
    editor.panel = PanelGroup::Sums;
    draw_parts(editor, ChipKind::CHOOSERS.into_iter().chain(ChipKind::ARITHMETIC));
    editor.fit_all();
    film.wait(55);
    let editor = fresh(&mut film);
    editor.panel = PanelGroup::Memory;
    draw_parts(editor, ChipKind::FLIPS.into_iter().chain(ChipKind::MEMORY));
    editor.fit_all();
    film.wait(55);
    let editor = fresh(&mut film);
    let [.., rom] = draw_lights(editor);
    editor.select([rom]);
    editor.fit_all();
    film.wait(50);
    film.harness.state_mut().editor_mut().select([]);
    film.harness.key_press(egui::Key::F5);
    film.wait(170);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_logic() {
    let mut film = Film::new("logic", Appearance::Light);
    let editor = fresh(&mut film);
    draw_gates(editor);
    editor.fit_all();
    film.wait(50);

    let editor = fresh(&mut film);
    let push = gate(editor, ChipKind::Push, 60.0, 120.0);
    let clock = gate(editor, ChipKind::Clock, 60.0, 240.0);
    editor.set_chip(clock, Chip { hertz: 1.5, ..Chip::new(ChipKind::Clock) });
    let nand = gate(editor, ChipKind::Nand, 260.0, 180.0);
    let lamp = editor.add_shape(ShapeKind::Lamp, pos2(480.0, 180.0));
    editor.select([]);
    editor.fit_all();
    film.wait(24);
    join(&mut film, push, nand);
    join(&mut film, clock, nand);
    let editor = film.harness.state_mut().editor_mut();
    wire(editor, nand, lamp, 0);
    editor.select([]);
    film.wait(8);
    film.harness.key_press(egui::Key::F5);
    film.wait(16);
    let button = place(&film, push);
    film.go(button, 16);
    film.button(true);
    film.wait(75);
    film.button(false);
    film.wait(20);

    let editor = fresh(&mut film);
    let [a, b, ..] = draw_adder(editor);
    editor.fit_all();
    film.wait(16);
    film.harness.key_press(egui::Key::F5);
    film.wait(16);
    for id in [a, b, a, b] {
        let switch = place(&film, id);
        film.go(switch, 14);
        film.click();
        film.wait(24);
    }
}
