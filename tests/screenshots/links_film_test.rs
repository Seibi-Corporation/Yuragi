//! Pages that answer, round colors, a stack and a disk:
//! `cargo test --release --test yuragi_tests film_of_links -- --ignored`.

use egui::pos2;
use yuragi::core::theme::{YuragiSwatch, YuragiTheme};
use yuragi::features::editor::{CircuitKind, Diagram, Fade, ObjectId, PageWay, ShapeKind, circuit};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

fn worded(film: &mut Film, kind: ShapeKind, x: f32, y: f32, words: &str) -> ObjectId {
    let editor = film.harness.state_mut().editor_mut();
    let id = editor.add_shape(kind, pos2(x, y));
    editor.start_text(id, Some(words.to_owned()));
    editor.finish_text(20.0);
    id
}

fn press(film: &mut Film, id: ObjectId) {
    let editor = film.harness.state().editor();
    let frame = editor.diagram().shape(id).unwrap().frame;
    let place = editor.camera.rect_to_screen(frame).center();
    film.go(place, 18);
    film.click();
    film.wait(46);
}

fn page(film: &mut Film, name: &str, content: &Diagram) {
    let editor = film.harness.state_mut().editor_mut();
    editor.add_page();
    let page = editor.diagram().page();
    editor.name_page(page, name);
    editor.use_widget(content);
    editor.select([]);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_links() {
    let mut film = Film::new("links", Appearance::Light);
    film.harness.state_mut().editor_mut().name_page(0, "Inicio");
    worded(&mut film, ShapeKind::Text, 250.0, -120.0, "¿Qué quieres ver?");
    let mut doors = Vec::new();
    for (index, (words, to)) in
        [("Pila", [217, 74, 43, 255]), ("Disco", [28, 95, 180, 255])].into_iter().enumerate()
    {
        let id = worded(&mut film, ShapeKind::Ellipse, index as f32 * 300.0, 40.0, words);
        let editor = film.harness.state_mut().editor_mut();
        editor.select([id]);
        editor.repaint(YuragiTheme::Light, |paint| {
            paint.fill = Some([255, 244, 226, 255]);
            paint.fade = Some(Fade { to, degrees: 0.0, round: Some([0.35, 0.3]) });
        });
        doors.push(id);
    }
    let mut backs = Vec::new();
    for (name, kind) in [("Pila", CircuitKind::Calls), ("Disco", CircuitKind::Disk)] {
        page(&mut film, name, &circuit(kind).unwrap());
        let bounds = film.harness.state().editor().diagram().bounds().unwrap();
        let (x, y) = (bounds.left() + 80.0, bounds.top() - 70.0);
        let back = worded(&mut film, ShapeKind::Rounded, x, y, "Volver");
        let editor = film.harness.state_mut().editor_mut();
        editor.paint(&[back], YuragiSwatch::Amber);
        editor.set_link(back, Some(PageWay::To(0)));
        backs.push(back);
    }
    let editor = film.harness.state_mut().editor_mut();
    for (door, page) in doors.iter().zip([1, 2]) {
        editor.turn_to(0);
        let to = editor.diagram().pages()[page].id;
        editor.set_link(*door, Some(PageWay::To(to)));
    }
    editor.select([doors[0]]);
    editor.fit_all();
    film.wait(60);
    film.harness.state_mut().editor_mut().start_test();
    film.wait(24);
    press(&mut film, doors[0]);
    let calls: Vec<_> = ["CALL", "CLK"]
        .map(|name| {
            let shapes = film.harness.state().editor().diagram().shapes();
            shapes.iter().find(|shape| shape.text == name).unwrap().id
        })
        .into();
    press(&mut film, calls[0]);
    press(&mut film, calls[1]);
    press(&mut film, calls[1]);
    press(&mut film, backs[0]);
    press(&mut film, doors[1]);
    film.wait(110);
    press(&mut film, backs[1]);
    film.wait(20);
}
