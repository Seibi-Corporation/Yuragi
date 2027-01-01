//! A ready-made animation that a person changes and keeps as a template:
//! `cargo test --test yuragi_tests film_of_template -- --ignored`.

use egui::pos2;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{ObjectId, Reach, Shape, StoryKind, TaleKind};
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

fn click_on(film: &mut Film, id: ObjectId, times: u8) {
    let editor = film.harness.state().editor();
    let place = editor.camera.to_screen(editor.diagram().shape(id).unwrap().frame.center());
    film.go(place, 18);
    for _ in 0..times {
        film.click();
        // Apart, or they would be a double click.
        film.wait(14);
    }
}

fn find(film: &Film, is_it: impl Fn(&Shape) -> bool) -> ObjectId {
    let shapes = film.harness.state().editor().diagram().shapes();
    shapes.iter().find(|shape| is_it(shape)).unwrap().id
}

/// The second worker takes the second job, at the same time as the first one.
fn share_the_work(film: &mut Film, second: ObjectId, job: ObjectId) {
    let first = find(film, |shape| shape.text == "1");
    let editor = film.harness.state_mut().editor_mut();
    editor.reach = Reach::This;
    for (state, color) in [(3, YuragiSwatch::Amber), (4, YuragiSwatch::Green)] {
        editor.select([job]);
        editor.show_state(state);
        let frame = |id| editor.diagram().shape(id).unwrap().frame;
        let worker = find_worker(editor.diagram().shapes(), second);
        let by = frame(second).center() - frame(worker).center();
        let place = frame(first).translate(by);
        editor.set_frame(job, place);
        editor.select([job, second]);
        editor.set_swatch(color);
    }
    for state in [7, 6, 5] {
        editor.remove_state(state);
    }
    editor.select([]);
}

fn find_worker(shapes: &[std::sync::Arc<Shape>], other: ObjectId) -> ObjectId {
    let name = |shape: &Shape| shape.tech.as_ref().map(|tech| tech.name.clone());
    let wanted = shapes.iter().find(|shape| shape.id == other).and_then(|shape| name(shape));
    shapes.iter().find(|shape| shape.id != other && name(shape) == wanted).unwrap().id
}

/// A part of this one is copied, and it goes to another animation.
fn paste_into_another(film: &mut Film) {
    let texts = AppLanguage::Spanish.texts();
    let editor = film.harness.state_mut().editor_mut();
    let before = editor.diagram().shapes().len();
    let side = editor.diagram().bounds().unwrap().right();
    editor.add_story(StoryKind::Tale(TaleKind::Topics), pos2(side + 480.0, 300.0));
    film.wait(10);
    press(film, texts.editor_take_apart);
    let editor = film.harness.state_mut().editor_mut();
    let second = editor.selection().ids().to_vec();
    editor.select([]);
    editor.fit_all();
    film.wait(40);
    let queue = find(film, |shape| {
        shape.tech.as_ref().is_some_and(|tech| tech.name == texts.tales_label_queue)
    });
    click_on(film, queue, 2);
    film.harness.state_mut().editor_mut().copy_selection();
    film.wait(16);
    let shapes = film.harness.state().editor().diagram().shapes();
    let wanted = |shape: &Shape| {
        second.contains(&shape.id)
            && shape.tech.as_ref().is_some_and(|tech| tech.name == texts.tales_label_publisher)
    };
    let place = shapes.iter().find(|shape| wanted(shape)).unwrap().id;
    click_on(film, place, 2);
    let editor = film.harness.state_mut().editor_mut();
    editor.paste();
    assert!(editor.diagram().shapes().len() > before + second.len());
    film.wait(60);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_template() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("template", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    editor.add_story(StoryKind::Tale(TaleKind::Jobs), pos2(400.0, 300.0));
    film.wait(30);
    press(&mut film, texts.editor_take_apart);
    film.wait(40);
    let called = |name: &'static str| {
        move |shape: &Shape| shape.tech.as_ref().is_some_and(|tech| tech.name == name)
    };
    let worker = find(&film, called(texts.tales_label_worker));
    click_on(&mut film, worker, 1);
    press(&mut film, texts.editor_like);
    film.wait(30);
    let second = film.harness.state().editor().selection().single().unwrap();
    let job = find(&film, |shape| shape.text == "2");
    share_the_work(&mut film, second, job);
    film.wait(30);
    film.harness.state_mut().editor_mut().select([second]);
    film.wait(10);
    for state in [0, 3, 4, 0] {
        film.harness.state_mut().editor_mut().show_state(state);
        film.wait(32);
    }
    // Its drawing opens: one of its gears is larger, and of another color.
    press(&mut film, texts.techs_open);
    film.wait(20);
    let parts = film.harness.state().editor().selection().ids().to_vec();
    let editor = film.harness.state_mut().editor_mut();
    editor.reach = Reach::All;
    let gear = parts[0];
    editor.select([gear]);
    film.wait(20);
    film.harness.state_mut().editor_mut().set_swatch(YuragiSwatch::Blue);
    film.wait(30);
    let editor = film.harness.state_mut().editor_mut();
    editor.select([]);
    editor.start_test();
    film.wait(4);
    film.harness.state_mut().editor_mut().fit_all();
    film.wait(20);
    let play = find(&film, |shape| shape.text == texts.editor_take_apart_play);
    click_on(&mut film, play, 1);
    film.wait(230);
    film.harness.state_mut().editor_mut().stop_test();
    film.wait(10);
    click_on(&mut film, worker, 1);
    film.harness.state_mut().editor_mut().select_all();
    film.wait(10);
    press(&mut film, texts.editor_widget_save);
    film.wait(50);
    paste_into_another(&mut film);
    film.save_sound();
}
