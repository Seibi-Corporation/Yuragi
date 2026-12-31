//! The timeline written as text.

use egui::pos2;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    EditorState, Film, FilmProperty, FilmText, MotionProblemKind as Kind, ObjectId, Recipe,
    ShapeKind,
};

use crate::helpers::sample_film::{draw_curves, draw_film};
use crate::helpers::sample_sound::draw_sounds;

fn names(state: &EditorState) -> Vec<(ObjectId, String)> {
    let shapes = state.diagram().shapes().iter();
    shapes.map(|shape| (shape.id, shape.text.clone())).collect()
}

fn write(state: &EditorState, language: AppLanguage) -> String {
    FilmText::write(state.diagram(), &names(state), language.texts())
}

fn read(state: &EditorState, text: &str) -> Result<Film, Vec<(usize, Kind)>> {
    let film = FilmText::read(text, state.diagram(), &names(state));
    film.map_err(|all| all.into_iter().map(|one| (one.line, one.kind)).collect())
}

/// Two figures, `Idea` and `Plan`, with nothing in the timeline.
fn two() -> EditorState {
    let mut state = EditorState::default();
    for name in ["Idea", "Plan"] {
        let id = state.add_shape(ShapeKind::Rounded, pos2(0.0, 0.0));
        state.start_text(id, Some(name.to_owned()));
        state.finish_text(0.0);
    }
    state
}

#[test]
fn what_is_written_can_be_read_in_every_language() {
    for draw in [
        |state: &mut EditorState| {
            draw_film(state);
        },
        |state: &mut EditorState| {
            draw_curves(state);
        },
        draw_sounds,
    ] {
        let mut state = EditorState::default();
        draw(&mut state);
        state.go_to(1.5);
        state.toggle_stop();
        for language in AppLanguage::ALL {
            let text = write(&state, language);
            let film = read(&state, &text).unwrap();
            // Written again it is the same, with other numbers inside.
            assert_eq!(film.stops, [1.5]);
            state.reel.time = 0.0;
            let mut other = EditorState::default();
            other.replace(state.diagram().clone());
            other.open_tab(yuragi::features::editor::StudioTab::Rig);
            other.set_film_code(text.clone(), &names(&state));
            assert!(other.studio().unwrap().problems().is_empty());
            assert_eq!(write(&other, language), text);
        }
    }
}

#[test]
fn a_person_writes_a_film() {
    let state = two();
    let text = "
        film 4
        stop 1, 2.5
        \"Idea\" from 0.5 to 3       # it comes first
          at 0.5: pop 0.4, curve soft
          at 2.5: leaves fade
          turn: 1 = 0, 2 = 90° curve past
        \"Plan\"
          color: 0 = blue, 3 = rojo
    "
    .replace("rojo", "ámbar");
    let film = read(&state, &text).unwrap();
    assert!((film.seconds - 4.0).abs() < 0.001);
    assert_eq!(film.stops, [1.0, 2.5]);
    let [idea, plan] = [&film.tracks[0], &film.tracks[1]];
    assert!((idea.start - 0.5).abs() < 0.001 && (idea.end - 3.0).abs() < 0.001);
    assert_eq!(idea.clips[0].animation.recipe, Recipe::Pop);
    assert!(idea.clips[1].goes_out);
    assert!((idea.value(FilmProperty::Turn, 2.0).unwrap() - 90.0).abs() < 0.001);
    assert!((plan.end - 4.0).abs() < 0.001, "to the end");
    assert_eq!(plan.line(FilmProperty::Color).unwrap().points.len(), 2);
    // In Spanish, without accents, and with no commas.
    let film =
        read(&state, "PELICULA 3s\n\"Plan\" desde 1\n en 1 brotar 0.5\n gira 1 = 5").unwrap();
    assert!((film.tracks[0].clips[0].animation.seconds - 0.5).abs() < 0.001);
}

#[test]
fn what_is_wrong_is_told_with_its_line() {
    let state = two();
    let near = |word: &str, other: &str| Kind::Unknown(word.into(), Some(other.into()));
    let cases = [
        ("film 4\nat 1 pop", 2, Kind::Loose),
        ("\"Nobody\"", 1, Kind::NoObject("Nobody".into())),
        ("\"Idea\"\nat 1 pip", 2, near("pip", "pop")),
        ("\"Idea\"\nopacty 0 = 0", 2, near("opacty", "opacity")),
        ("\"Idea\"\nopacity 0 = 200", 2, Kind::TooFar("opacity".into())),
        ("\"Idea\"\nopacity 2 = 0, 1 = 5", 2, Kind::Order),
        ("\"Idea\"\nopacity 2", 2, Kind::NoNumber("opacity".into())),
        ("\"Idea\" from 3 to 2", 1, Kind::Order),
        ("\"Idea\"\n\"Idea\"", 2, Kind::Unexpected("Idea".into())),
        ("film", 1, Kind::NoNumber("film".into())),
        ("film 99999", 1, Kind::TooFar("film".into())),
        ("sound \"Song\"", 1, Kind::NoObject("Song".into())),
        ("\"Idea\"\nat 1", 2, Kind::Unfinished),
        ("film 4 5", 1, Kind::Unexpected("5".into())),
        ("\"\"", 1, Kind::NotClosed),
    ];
    for (text, line, kind) in cases {
        assert_eq!(read(&state, text).unwrap_err(), [(line, kind)], "{text}");
    }
}

#[test]
fn two_figures_with_the_same_name_are_told_apart() {
    let mut state = two();
    let id = state.add_shape(ShapeKind::Ellipse, pos2(0.0, 0.0));
    state.start_text(id, Some("Idea".to_owned()));
    state.finish_text(0.0);
    state.select([id]);
    state.add_clip(Recipe::Pop);
    let text = write(&state, AppLanguage::English);
    assert!(text.contains(&format!("\"Idea\" {} from", id.0)), "{text}");
    assert_eq!(read(&state, &text).unwrap().tracks[0].object, id);
}

#[test]
fn no_text_breaks_it() {
    // Anything that a person can leave half written.
    let state = two();
    let whole = "film 4\nstop 1\n\"Idea\" from 0 to 3\nat 0 leaves pop 0.6 curve 0 0 1 1\nx 0 = 1";
    for end in 0..whole.len() {
        let _ = read(&state, &whole[..end]);
        let _ = read(&state, &whole[end..]);
    }
}
