//! A computer from scratch, circuit by circuit:
//! `cargo test --test yuragi_tests film_of_circuits -- --ignored`.

use egui::pos2;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{CircuitKind, Diagram, ObjectId, PanelGroup, circuit};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

fn press(film: &mut Film, label: &str) {
    film.harness.get_by_label(label).scroll_to_me();
    film.wait(4);
    let place = film.harness.get_by_label(label).rect().center();
    film.go(place, 16);
    film.click();
    film.wait(14);
}

fn find(film: &Film, name: &str) -> ObjectId {
    let shapes = film.harness.state().editor().diagram().shapes();
    shapes.iter().find(|shape| shape.text == name).unwrap().id
}

fn open(film: &mut Film, kind: CircuitKind) {
    let editor = film.harness.state_mut().editor_mut();
    editor.stop_test();
    editor.replace(Diagram::default());
    editor.add_pieces(&circuit(kind).unwrap(), pos2(0.0, 0.0));
    editor.select([]);
    editor.start_test();
    film.wait(4);
    film.harness.state_mut().editor_mut().fit_all();
    film.wait(24);
}

fn click_on(film: &mut Film, name: &str) {
    let id = find(film, name);
    let editor = film.harness.state().editor();
    let place = editor.camera.to_screen(editor.diagram().shape(id).unwrap().frame.center());
    film.go(place, 14);
    film.click();
    film.wait(16);
}

fn keys(film: &mut Film, name: &str, value: u64) {
    let id = find(film, name);
    let editor = film.harness.state_mut().editor_mut();
    editor.player_mut().unwrap().set_keys(id, value);
    film.wait(24);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_circuits() {
    use CircuitKind as Kind;
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("circuits", Appearance::Light);
    film.harness.state_mut().editor_mut().panel = PanelGroup::Computer;
    film.wait(20);
    press(&mut film, texts.circuits_kind_xor);
    film.wait(30);
    press(&mut film, texts.circuits_group_gates);
    press(&mut film, texts.circuits_group_sums);
    film.wait(16);
    open(&mut film, Kind::Xor);
    for name in ["A", "B", "A"] {
        click_on(&mut film, name);
    }
    open(&mut film, Kind::Adder);
    for (name, value) in [("A", 5), ("B", 9), ("A", 12)] {
        keys(&mut film, name, value);
    }
    open(&mut film, Kind::FlipD);
    for name in ["D", "CLK", "D", "CLK"] {
        click_on(&mut film, name);
    }
    for (kind, pictures) in
        [(Kind::Registers, 50), (Kind::Counter, 110), (Kind::Control, 50), (Kind::Timer, 110)]
    {
        open(&mut film, kind);
        film.wait(pictures);
    }
    open(&mut film, Kind::Spi);
    keys(&mut film, "D", 0xA5);
    film.wait(90);
    for (kind, pictures) in
        [(Kind::Uart, 60), (Kind::Video, 90), (Kind::Cache, 60), (Kind::Computer, 480)]
    {
        open(&mut film, kind);
        film.wait(pictures);
    }
    film.save_sound();
}
