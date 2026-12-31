//! The movements, as a person would do them, written picture by picture:
//! `cargo test --test yuragi_tests film_of -- --ignored`.

use egui::{Key, Modifiers, Rect, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::motion::YuragiCurve;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Animation, BlockKind, CurveTarget, Effect, Event, Recipe, ShapeKind, Slot,
};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_stretch_and_split() {
    let mut film = Film::new("stretch", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    let mut centers = Vec::new();
    for (kind, x, swatch) in [
        (ShapeKind::Ellipse, 160.0, YuragiSwatch::Vermilion),
        (ShapeKind::Rounded, 330.0, YuragiSwatch::Blue),
    ] {
        let id = editor.add_shape(kind, pos2(x, 160.0));
        editor.set_frame(id, Rect::from_center_size(pos2(x, 160.0), vec2(128.0, 112.0)));
        editor.set_swatch(swatch);
        centers.push(editor.camera.to_screen(pos2(x, 160.0)));
    }
    editor.select([]);
    film.wait(8);
    film.go(centers[0], 16);
    film.key(Key::A, true);
    film.button(true);
    for to in [vec2(560.0, 0.0), vec2(560.0, 330.0), vec2(40.0, 300.0)] {
        film.go(centers[0] + to, 14);
        film.wait(16);
    }
    film.button(false);
    film.key(Key::A, false);
    film.wait(16);
    film.go(centers[1], 18);
    film.key(Key::D, true);
    film.click();
    film.key(Key::D, false);
    film.wait(55);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_morph() {
    let mut film = Film::new("morph", Appearance::Dark);
    let editor = film.harness.state_mut().editor_mut();
    let mut add = |kind, x: f32, size, swatch, text: &str| {
        let id = editor.add_shape(kind, pos2(x, 280.0));
        editor.set_frame(id, Rect::from_center_size(pos2(x, 280.0), size));
        editor.set_swatch(swatch);
        editor.start_text(id, Some(text.to_owned()));
        editor.finish_text(0.0);
        id
    };
    let size = vec2(176.0, 96.0);
    let from = add(ShapeKind::Rounded, 260.0, size, YuragiSwatch::Vermilion, "Haz clic");
    let into = add(ShapeKind::Diamond, 700.0, vec2(224.0, 208.0), YuragiSwatch::Blue, "Listo");
    let script = editor.add_script(from, Event::Pressed);
    let effect = Effect::Morph { into, seconds: 1.0, curve: YuragiCurve::OVERSHOOT };
    let slot = Slot { script, within: None, index: 0 };
    editor.add_block(slot, BlockKind::Do { target: from, effect });
    editor.select([]);
    editor.start_test();
    film.wait(3);
    let shape = film.harness.state().editor().diagram().shape(from).unwrap().frame.center();
    let place = film.harness.state().editor().camera.to_screen(shape);
    film.go(place, 24);
    film.click();
    film.go(place + vec2(0.0, 160.0), 20);
    film.wait(50);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_curve() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("curve", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    let id = editor.add_shape(ShapeKind::Rounded, pos2(160.0, 160.0));
    editor.set_swatch(YuragiSwatch::Green);
    let entrance = Animation::new(Recipe::Drop, 1.0);
    editor.set_entrance(id, Some(entrance));
    editor.edit_curve(CurveTarget::Entrance(id), entrance.curve);
    film.wait(20);
    for (name, by) in
        [(texts.editor_curve_end, vec2(-20.0, -40.0)), (texts.editor_curve_start, vec2(-30.0, 0.0))]
    {
        let handle = film.harness.get_by_label(name).rect().center();
        film.go(handle, 18);
        film.button(true);
        film.go(handle + by, 26);
        film.button(false);
        film.wait(30);
    }
    let accept = film.harness.get_by_label(texts.editor_curve_use).rect().center();
    film.go(accept, 18);
    film.click();
    film.wait(10);
    film.harness.get_by_label(texts.editor_preview).scroll_to_me();
    film.wait(8);
    let play = film.harness.get_by_label(texts.editor_preview).rect().center();
    film.go(play, 18);
    film.click();
    film.wait(50);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_code() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("code", Appearance::Dark);
    let editor = film.harness.state_mut().editor_mut();
    let id = editor.add_shape(ShapeKind::Rounded, pos2(160.0, 160.0));
    editor.set_swatch(YuragiSwatch::Vermilion);
    editor.set_entrance(id, Some(Animation::new(Recipe::Pop, 1.6)));
    editor.edit_animation(Some(CurveTarget::Entrance(id)), texts);
    film.wait(30);
    let mut code = String::new();
    let lines = "0%: tamaño 60%\n50%: ancho 130%, alto 80%, gira 8\n100%: tamaño 100%, gira 0\n\
                 fuerza = 40 * (1 - t)\ny = fuerza * sin(t * 720)\n";
    for letters in lines.chars().collect::<Vec<_>>().chunks(2) {
        code.extend(letters);
        let editor = film.harness.state_mut().editor_mut();
        editor.animation_editing_mut().unwrap().set_code(code.clone());
        film.step();
    }
    film.wait(75);
    let point = film.harness.get_by_label(&texts.motion_point("50")).rect().center();
    film.go(point, 16);
    film.button(true);
    film.go(point - vec2(90.0, 0.0), 24);
    film.button(false);
    film.wait(60);
    let save = film.harness.get_by_label(texts.motion_save).rect().center();
    film.go(save, 16);
    film.click();
    film.wait(55);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_shortcuts() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("shortcuts", Appearance::Light);
    film.harness.key_press(Key::F1);
    film.wait(30);
    let name = texts.settings_keys_of(texts.editor_test, "F5");
    let test = film.harness.get_by_label(&name).rect().center();
    film.go(test, 20);
    film.click();
    film.wait(24);
    film.harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    film.wait(50);
    film.click();
    film.wait(20);
    film.harness.key_press_modifiers(Modifiers::COMMAND, Key::T);
    film.wait(40);
}
