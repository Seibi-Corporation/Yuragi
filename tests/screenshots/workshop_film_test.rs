//! A widget drawn part by part, and an SVG that comes to life:
//! `cargo test --test yuragi_tests film_of_workshop -- --ignored`.

use egui::{Pos2, Rect, Vec2, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::motion::YuragiCurve;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Animation, BlockKind, Diagram, Effect, Event, Order, Parade, Recipe, ShapeKind, Slot, SvgReader,
};
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;
use crate::helpers::sample_drawing::ROBOT;

fn press(film: &mut Film, label: &str) {
    film.harness.get_by_label(label).scroll_to_me();
    film.wait(4);
    let place = film.harness.get_by_label(label).rect().center();
    film.go(place, 16);
    film.click();
    film.wait(12);
}

fn drag(film: &mut Film, from: Pos2, to: Pos2) {
    film.go(from, 14);
    film.button(true);
    film.go(to, 24);
    film.button(false);
    film.wait(8);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_workshop() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("workshop", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    let place = |x: f32, size: f32| Rect::from_center_size(pos2(x, 230.0), Vec2::splat(size));
    let moon = editor.add_shape(ShapeKind::Ellipse, pos2(300.0, 230.0));
    editor.set_frame(moon, place(300.0, 240.0));
    editor.set_swatch(YuragiSwatch::Amber);
    let bite = editor.add_shape(ShapeKind::Ellipse, pos2(370.0, 200.0));
    editor.set_frame(bite, place(380.0, 200.0));
    editor.select([moon, bite]);
    film.wait(20);
    press(&mut film, texts.editor_combine_cut);
    press(&mut film, texts.editor_points);
    let editor = film.harness.state().editor();
    let knots = editor.contours(moon).unwrap()[0].knots.clone();
    let far = |one: &Pos2, two: &Pos2| one.y.total_cmp(&two.y);
    let low = knots.iter().map(|knot| knot.place()).max_by(far).unwrap();
    let from = editor.camera.to_screen(low);
    drag(&mut film, from, from + vec2(-40.0, 70.0));
    film.wait(16);

    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let robot = SvgReader::read(ROBOT).unwrap();
    editor.add_widget(&robot, pos2(430.0, 260.0));
    editor.fit_all();
    film.wait(30);
    let parade =
        Parade { animation: Animation::new(Recipe::Drop, 0.9), gap: 0.18, order: Order::Backwards };
    film.harness.state_mut().editor_mut().parade(parade);
    film.wait(85);

    let editor = film.harness.state_mut().editor_mut();
    let ids = editor.selected_widget();
    editor.add_state("contento");
    editor.select([ids[0], ids[1]]);
    editor.nudge(vec2(0.0, -20.0));
    editor.select([ids[1]]);
    editor.set_swatch(YuragiSwatch::Green);
    editor.select([ids[7]]);
    let heart = editor.diagram().shape(ids[7]).unwrap().frame;
    editor.set_frame(ids[7], heart.scale_from_center(1.5));
    editor.select([ids[2]]);
    let head = editor.add_script(ids[2], Event::Pressed);
    for (index, state) in [(0, 1), (1, 0)] {
        let effect = Effect::GoTo { state, seconds: 0.7, curve: YuragiCurve::OVERSHOOT };
        let slot = Slot { script: head, within: None, index };
        editor.add_block(slot, BlockKind::Do { target: ids[2], effect });
    }
    editor.show_state(0);
    for shape in ids {
        editor.set_entrance(shape, None);
    }
    editor.select([]);
    film.wait(20);
    film.harness.key_press(egui::Key::F5);
    film.wait(10);
    let editor = film.harness.state().editor();
    let head = editor.diagram().shapes()[2].frame.center();
    let head = editor.camera.to_screen(head);
    film.go(head, 18);
    film.click();
    film.go(head + vec2(230.0, 60.0), 14);
    film.wait(60);
}
