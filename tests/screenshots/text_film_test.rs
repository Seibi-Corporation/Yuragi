//! Diagrams from a text: `cargo test --test yuragi_tests film_of_text -- --ignored`.

use yuragi::features::editor::{Arrange, Diagram, Toward};
use yuragi::features::settings::Appearance;

use super::movement_film_test::Film;
use crate::helpers::sample_texts::{FLOW, LIST, SEQUENCE, SQL};

/// Writes in the window as a person does, and leaves it in the diagram.
fn write(film: &mut Film, text: &str, renews: bool) {
    let editor = film.harness.state_mut().editor_mut();
    editor.open_text(None);
    let known = editor.from_text().map(|open| open.text.clone()).unwrap_or_default();
    let from = if renews { known.len() } else { 0 };
    film.wait(12);
    let ends = text.char_indices().map(|(place, letter)| place + letter.len_utf8());
    for (index, end) in ends.filter(|end| *end > from).enumerate() {
        text[..end]
            .clone_into(&mut film.harness.state_mut().editor_mut().from_text_mut().unwrap().text);
        if index % 4 == 0 {
            film.wait(1);
        }
    }
    film.wait(24);
    film.harness.state_mut().editor_mut().use_text(renews);
    film.wait(50);
}

fn clean(film: &mut Film) {
    film.harness.state_mut().editor_mut().replace(Diagram::default());
    film.wait(8);
}

#[test]
#[ignore = "it only makes the pictures of a video"]
fn film_of_text() {
    let mut film = Film::new("text", Appearance::Light);
    clean(&mut film);
    write(&mut film, FLOW, false);
    clean(&mut film);
    write(&mut film, LIST, false);
    write(&mut film, &[LIST, "\n    - Con amigos\n    - En video"].concat(), true);
    let ways = [
        Arrange::Tree(Toward::Down),
        Arrange::Radial,
        Arrange::Circle,
        Arrange::Organic,
        Arrange::Tree(Toward::Right),
    ];
    film.harness.state_mut().editor_mut().select([]);
    for way in ways {
        let editor = film.harness.state_mut().editor_mut();
        editor.arrange_way = way;
        editor.arrange();
        film.wait(45);
    }
    for text in [SQL, SEQUENCE] {
        clean(&mut film);
        write(&mut film, text, false);
        film.harness.state_mut().editor_mut().select([]);
        film.wait(30);
    }
}
