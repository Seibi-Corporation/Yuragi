//! Gates that work: `cargo test --test yuragi_tests film_of_logic -- --ignored`.

use egui::{Pos2, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::theme::YuragiCanvas;
use yuragi::features::editor::{
    Chip, ChipKind, DevicePlaces, Diagram, EditorState, End, Flow, ObjectId, PanelGroup, PinId,
    ShapeKind,
};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;
use crate::helpers::sample_logic::{
    draw_adder, draw_computer, draw_gates, draw_lights, draw_parts, gate, wire, wire_from,
};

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
fn film_of_parts() {
    let mut film = Film::new("parts", Appearance::Light);
    let editor = fresh(&mut film);
    draw_adder(editor);
    editor.fit_all();
    film.wait(24);
    let editor = film.harness.state_mut().editor_mut();
    editor.select_all();
    film.wait(20);
    press_named(&mut film, "Hacer una pieza");
    film.wait(30);

    // Two of them and an OR add three numbers.
    let editor = film.harness.state_mut().editor_mut();
    let part = editor.single_shape().unwrap().clone();
    let inner = part.inner.as_deref().unwrap().clone();
    let editor = fresh(&mut film);
    let mut diagram = Diagram::default();
    let [first, second] =
        [pos2(200.0, 0.0), pos2(480.0, 72.0)].map(|corner| diagram.add_part(inner.clone(), corner));
    editor.replace(diagram);
    let pin = |name: &str| part.pins.iter().find(|pin| pin.name == name).unwrap().id;
    let [a, b, sum, carry] = ["A", "B", "Suma", "Acarreo"].map(pin);
    let inputs = [8.0, 76.0, 152.0].map(|y| editor.add_shape(ShapeKind::Switch, pos2(60.0, y)));
    let or = gate(editor, ChipKind::Or, 760.0, 200.0);
    let lamps = [90.0, 200.0].map(|y| editor.add_shape(ShapeKind::Lamp, pos2(940.0, y)));
    for (from, to, input) in [(inputs[0], first, a), (inputs[1], first, b), (inputs[2], second, b)]
    {
        wire(editor, from, to, input);
    }
    wire_from(editor, first, sum, second, a);
    wire_from(editor, first, carry, or, 2);
    wire_from(editor, second, carry, or, 1);
    editor.start_connector(End { shape: second, pin: Some(sum) }, pos2(0.0, 0.0));
    editor.finish_gesture(pos2(940.0, 90.0), Some(lamps[0]));
    wire(editor, or, lamps[1], 0);
    editor.select([]);
    editor.fit_all();
    film.wait(40);
    film.harness.key_press(egui::Key::F5);
    film.wait(16);
    for id in inputs {
        let place = place(&film, id);
        film.go(place, 14);
        film.click();
        film.wait(24);
    }

    let editor = fresh(&mut film);
    editor.panel = PanelGroup::Devices;
    draw_parts(editor, ChipKind::ELECTRIC.into_iter().chain([ChipKind::Block]));
    editor.fit_all();
    film.wait(60);
}

/// Goes to a control by its name and presses it.
fn press_named(film: &mut Film, name: &str) {
    film.harness.get_by_label(name).scroll_to_me();
    film.wait(12);
    let place = film.harness.get_by_label(name).rect().center();
    film.go(place, 14);
    film.click();
    film.wait(14);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_tools() {
    let mut film = Film::new("tools", Appearance::Light);
    let editor = fresh(&mut film);
    draw_adder(editor);
    editor.fit_all();
    film.wait(20);
    film.harness.key_press(egui::Key::F5);
    film.wait(16);
    press_named(&mut film, "Tabla de verdad");
    film.wait(14);
    for row in ["A 0 B 1, da Suma 1 Acarreo 0", "A 1 B 1, da Suma 0 Acarreo 1"] {
        press_named(&mut film, row);
        film.wait(14);
    }
    press_named(&mut film, "Cerrar");
    film.wait(20);

    let editor = fresh(&mut film);
    draw_lights(editor);
    editor.fit_all();
    film.wait(16);
    film.harness.key_press(egui::Key::F5);
    film.wait(16);
    press_named(&mut film, "Diagrama de tiempos");
    film.wait(90);
    press_named(&mut film, "Pausar");
    for _ in 0..5 {
        press_named(&mut film, "Un latido");
    }
    press_named(&mut film, "Seguir");
    film.wait(50);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_computer() {
    let mut film = Film::new("computer", Appearance::Light);
    let editor = fresh(&mut film);
    editor.panel = PanelGroup::Devices;
    // Every key moves something else.
    let [dip, bar, digits] = [
        (ChipKind::Dip, 120.0, 60.0),
        (ChipKind::LedBar, 420.0, 60.0),
        (ChipKind::Digits, 420.0, 160.0),
    ]
    .map(|(kind, x, y)| gate(editor, kind, x, y));
    let pad = gate(editor, ChipKind::Keypad, 110.0, 280.0);
    let number = gate(editor, ChipKind::Segments, 420.0, 260.0);
    wire(editor, dip, bar, 1);
    for target in [digits, number] {
        let from = End { shape: dip, pin: Some(PinId::OUT) };
        editor.start_connector(from, pos2(0.0, 0.0));
        let shape = editor.diagram().shape(target).unwrap();
        let place = shape.pin(Some(1)).unwrap().place(shape.frame);
        editor.finish_gesture(place, Some(target));
    }
    let other = gate(editor, ChipKind::Digits, 420.0, 380.0);
    wire(editor, pad, other, 1);
    editor.select([]);
    editor.fit_all();
    film.wait(40);
    film.harness.key_press(egui::Key::F5);
    film.wait(16);
    for index in [7, 5, 0, 2] {
        press_key(&mut film, dip, index);
    }
    for index in [7, 10] {
        press_key(&mut film, pad, index);
    }

    let editor = fresh(&mut film);
    editor.panel = PanelGroup::Devices;
    let [_, cpu, ..] = draw_computer(editor);
    editor.select([cpu]);
    editor.fit_all();
    film.wait(60);
    film.harness.state_mut().editor_mut().select([]);
    film.harness.key_press(egui::Key::F5);
    film.wait(150);
}

fn press_key(film: &mut Film, id: ObjectId, index: usize) {
    let editor = film.harness.state().editor();
    let shape = editor.diagram().shape(id).unwrap();
    let chip = shape.chip.unwrap();
    let mut body = shape.frame;
    body.max.x -= YuragiCanvas::CHIP_LEG;
    let key = DevicePlaces::place(&chip, DevicePlaces::screen(&chip, body), index);
    let place = editor.camera.to_screen(key.center());
    film.go(place, 14);
    film.button(true);
    film.wait(8);
    film.button(false);
    film.wait(12);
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
