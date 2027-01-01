//! From an easy program to what the processor does:
//! `cargo test --test yuragi_tests film_of_compiler -- --ignored`.

use egui::{Key, Modifiers, Role, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{Chip, Diagram};
use yuragi::features::settings::Appearance;

use crate::helpers::film::Film;
use crate::helpers::sample_logic::draw_computer;

/// It stays close to what a person writes the first time.
const PROGRAM: &str = "\
// Saluda y cuenta
escribe \"Hola \"
n = 1
repite 9 {
    si n % 2 == 0 {
        muestra '0' + n
    } sino {
        escribe \".\"
    }
    n = n + 1
}";
/// Beats in each second, so that it is seen as it happens and nobody waits.
const FAST: f32 = 60.0;

fn press(film: &mut Film, label: &str) {
    let place = film.harness.get_by_label(label).rect().center();
    film.go(place, 16);
    film.click();
    film.wait(12);
}

fn write(film: &mut Film) {
    let ends = PROGRAM.char_indices().map(|(place, letter)| place + letter.len_utf8());
    for (index, end) in ends.enumerate() {
        let open = film.harness.state_mut().editor_mut().compiling_mut().unwrap();
        PROGRAM[..end].clone_into(&mut open.text);
        if index % 2 == 0 {
            film.wait(1);
        }
    }
    film.wait(30);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_compiler() {
    let texts = AppLanguage::Spanish.texts();
    let mut film = Film::new("compiler", Appearance::Light);
    let editor = film.harness.state_mut().editor_mut();
    let [clock, cpu, ..] = draw_computer(editor);
    let chip = editor.diagram().shape(clock).unwrap().chip.unwrap();
    editor.set_chip(clock, Chip { hertz: FAST, ..chip });
    editor.fit_all();
    film.wait(24);
    film.harness.state_mut().editor_mut().select([cpu]);
    film.wait(16);
    press(&mut film, texts.compiler_easy);
    press(&mut film, texts.compiler_open);
    film.harness.state_mut().editor_mut().compiling_mut().unwrap().text.clear();
    press(&mut film, texts.compiler_words);
    write(&mut film);
    press(&mut film, texts.compiler_tree);
    film.wait(30);
    let tree = film.harness.get_by_role(Role::Image).rect();
    film.go(tree.center(), 14);
    film.button(true);
    film.go(tree.center() + vec2(-170.0, -120.0), 36);
    film.button(false);
    film.wait(30);
    press(&mut film, texts.compiler_orders);
    film.wait(50);
    press(&mut film, texts.compiler_use);
    film.harness.state_mut().editor_mut().select([]);
    film.harness.state_mut().editor_mut().fit_all();
    film.wait(20);
    film.harness.state_mut().editor_mut().start_test();
    film.wait(260);
    film.harness.state_mut().editor_mut().stop_test();
    // The tree goes to the diagram too, in loose pieces.
    let example = PROGRAM;
    let editor = film.harness.state_mut().editor_mut();
    editor.replace(Diagram::default());
    editor.open_compiler(None, example);
    film.wait(20);
    press(&mut film, texts.compiler_tree_use);
    film.harness.state_mut().editor_mut().fit_all();
    film.wait(50);
    film.harness.key_press_modifiers(Modifiers::NONE, Key::Escape);
    film.wait(20);
}
