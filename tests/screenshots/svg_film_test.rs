//! Drawings by their code and with any color:
//! `cargo test --test yuragi_tests film_of_svg -- --ignored`.

use egui::{Role, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{Diagram, ShapeKind};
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

/// Changes a part of the code as a person does: it goes away, and the new one
/// is written.
fn rewrite(film: &mut Film, was: &str, new: &str) {
    let text = film.harness.state().editor().svg().unwrap().text.clone();
    let (before, after) = text.split_once(was).unwrap();
    let mut steps: Vec<_> = (0..was.len()).rev().map(|end| was[..end].to_owned()).collect();
    steps.extend(
        (1..=new.len()).filter(|end| new.is_char_boundary(*end)).map(|end| new[..end].to_owned()),
    );
    for step in steps {
        film.harness.state_mut().editor_mut().svg_mut().unwrap().text =
            [before, &step, after].concat();
        film.wait(1);
    }
    film.wait(18);
}

/// Pulls a slider from where it is to a part of its band.
fn slide(film: &mut Film, label: &str, to: f32) {
    let band = film.harness.get_by_role_and_label(Role::Slider, label).rect();
    film.go(band.center(), 12);
    film.button(true);
    film.go(pos2(egui::lerp(band.x_range(), to), band.center().y), 30);
    film.button(false);
    film.wait(10);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_svg() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("svg", Appearance::Light);
    film.wait(16);
    press(&mut film, texts.svg_new);
    film.wait(24);
    rewrite(&mut film, "r=\"18\"", "r=\"26\"");
    rewrite(&mut film, "#1c2f6b", "#7a1f4b");
    let words = "  <text x=\"14\" y=\"30\" font-size=\"18\" fill=\"#fff\">Yuragi</text>\n</svg>";
    rewrite(&mut film, "</svg>", words);
    film.wait(20);
    press(&mut film, texts.svg_use);
    film.harness.state_mut().editor_mut().fit_all();
    film.wait(50);
    // It is made of pieces: the sun goes away from the mountain.
    let editor = film.harness.state_mut().editor_mut();
    let sun = editor.diagram().shapes()[1].id;
    editor.select([sun]);
    film.wait(10);
    for _ in 0..24 {
        film.harness.state_mut().editor_mut().nudge(vec2(-4.0, -1.5));
        film.wait(1);
    }
    film.wait(24);
    // Any color for a figure of the app.
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    let id = editor.add_shape(ShapeKind::Parallelogram, pos2(0.0, 0.0));
    editor.start_text(id, Some("Cualquier color".to_owned()));
    editor.finish_text(20.0);
    editor.select([id]);
    editor.fit_all();
    film.wait(20);
    press(&mut film, texts.svg_colors);
    let select = film.harness.get_by_role_and_label(Role::ComboBox, texts.svg_inside);
    let place = select.rect().center();
    film.go(place, 12);
    film.click();
    film.wait(12);
    let choice = film.harness.get_by_role_and_label(Role::RadioButton, texts.svg_fade);
    let place = choice.rect().center();
    film.go(place, 12);
    film.click();
    film.wait(16);
    for (label, hue) in [(texts.svg_from, 0.9), (texts.svg_to, 0.6)] {
        let start = [label, ": "].concat();
        let paint = film.harness.state().editor().selected_shapes().next().unwrap();
        let paint = paint.drawing.as_ref().unwrap().paint().unwrap();
        let color = if label == texts.svg_from { paint.fill } else { paint.fade.map(|one| one.to) };
        let code = yuragi::core::theme::YuragiColorCode::write(color.unwrap());
        press(&mut film, &[start, code].concat());
        slide(&mut film, texts.svg_hue, hue);
        slide(&mut film, texts.svg_saturation, 0.85);
        slide(&mut film, texts.svg_light, 0.9);
        film.harness.key_press(egui::Key::Escape);
        film.wait(14);
    }
    for label in [texts.svg_right, texts.svg_across, texts.svg_right] {
        press(&mut film, label);
        film.wait(14);
    }
    press(&mut film, texts.svg_see);
    film.wait(40);
    press(&mut film, texts.svg_change);
    film.wait(40);
}
