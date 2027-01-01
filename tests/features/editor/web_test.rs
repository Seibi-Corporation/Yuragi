//! A document as one page of the internet. `files_for_a_browser` writes some,
//! and `tools/web_check.py` uses them in a real one.

use egui::{pos2, vec2};
use yuragi::core::l10n::AppLanguage;
use yuragi::core::motion::YuragiCurve;
use yuragi::core::theme::{YuragiSwatch, YuragiTheme};
use yuragi::features::editor::{
    BlockKind, Diagram, Drawio, EditorState, Effect, Event, ExportKind, ExportLooks, ExportOrder,
    PageWay, ShapeKind, StillCamera, Story, StoryKind, UnfoldWords, unfold,
};

use crate::helpers::math_scenes::{SQUARES, add_formula};
use crate::helpers::sample_circuit::{draw_circuit, draw_script};
use crate::helpers::sample_film::draw_film;
use crate::helpers::sample_texts::DRAWIO;

fn web(pages: Vec<(&str, Diagram)>) -> String {
    let texts = AppLanguage::Spanish.texts();
    let looks = ExportLooks { theme: YuragiTheme::Light, texts, pack: None, logos: None };
    let ids = (0..).take(pages.len()).collect();
    let pages = pages.into_iter().map(|(name, page)| (name.to_owned(), page)).collect();
    let order = ExportOrder { kind: ExportKind::Web, pages, ids, size: 1.0, ..Default::default() };
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("page.html");
    StillCamera::write(&order, &looks, &path, &|_| {}).unwrap();
    std::fs::read_to_string(path).unwrap()
}

fn drawn(draw: impl FnOnce(&mut EditorState)) -> Diagram {
    let mut state = EditorState::default();
    draw(&mut state);
    state.diagram().clone()
}

/// A box with two states, that goes from one to the other, moves another one
/// and then goes to the next page.
fn widget() -> Diagram {
    let mut state = EditorState::default();
    let key = state.add_shape(ShapeKind::Rounded, pos2(0.0, 0.0));
    let other = state.add_shape(ShapeKind::Ellipse, pos2(320.0, 0.0));
    let next = state.add_shape(ShapeKind::Button, pos2(0.0, 220.0));
    for (id, words) in [(key, "Abrir"), (other, "Mover"), (next, "Siguiente")] {
        state.start_text(id, Some(words.to_owned()));
        state.finish_text(0.0);
    }
    let mut diagram = state.diagram().clone();
    diagram.connect(key, other);
    diagram.add_state(&[key], "open");
    let shape = diagram.shape_mut(key).unwrap();
    shape.swatch = YuragiSwatch::Green;
    shape.frame = egui::Rect::from_center_size(shape.frame.center(), vec2(220.0, 140.0));
    shape.text = "Abierto".to_owned();
    diagram.show_state(&[key], 0);
    let mut pieces = |source, kinds: Vec<BlockKind>| {
        let script = diagram.add_script(source, Event::Pressed);
        for (index, kind) in kinds.into_iter().enumerate() {
            diagram.add_block(yuragi::features::editor::Slot { script, within: None, index }, kind);
        }
    };
    let curve = YuragiCurve::EASE_IN_OUT;
    pieces(
        key,
        vec![BlockKind::Do { target: key, effect: Effect::NextState { seconds: 0.3, curve } }],
    );
    pieces(
        other,
        vec![
            BlockKind::Move { target: other, by: [0.0, 120.0], seconds: 0.3, curve },
            BlockKind::Do { target: other, effect: Effect::Paint(YuragiSwatch::Blue) },
        ],
    );
    pieces(next, vec![BlockKind::Turn { to: PageWay::Next }]);
    diagram
}

fn told() -> Diagram {
    let words = UnfoldWords { label: &|_| "", step: &|step| format!("{step}") };
    unfold(&Story::new(StoryKind::Binary), &words)
}

#[test]
fn a_page_says_everything_and_asks_for_nothing() {
    let page =
        web(vec![("Uno </script>", widget()), ("Dos", drawn(|state| _ = draw_circuit(state)))]);
    assert!(page.starts_with("<!doctype html>\n<html lang=\"es\">"));
    assert!(page.contains("<title>Uno &lt;/script&gt;</title>"));
    assert_eq!(page.matches("</script>").count(), 2, "the words of a person close nothing");
    // It opens without internet.
    for outside in ["src=\"http", "href=\"http", "@import", "url(http"] {
        assert!(!page.contains(outside), "{outside}");
    }
    for words in ["Abrir", "Abierto", "Siguiente", "\"next_state\"", "--focus: #"] {
        assert!(page.contains(words), "{words}");
    }
}

#[test]
fn the_rules_of_the_page_know_every_piece() {
    // A piece that is new in the app has to be told to the page too.
    let player = include_str!("../../../assets/web/player.js");
    for name in [
        "turn_on",
        "turn_off",
        "toggle",
        "copy",
        "set_level",
        "paint",
        "show",
        "hide",
        "animate",
        "morph",
        "go_to",
        "next_state",
        "previous_state",
        "each_state",
        "wait",
        "repeat",
        "forever",
        "turn",
        "move",
        "pressed",
        "dragged",
        "dropped",
        "turned_on",
        "turned_off",
        "changed",
        "started",
        "is_on",
        "is_off",
        "above",
    ] {
        assert!(player.contains(name), "{name}");
    }
}

#[test]
#[ignore = "it writes files, for a browser"]
fn files_for_a_browser() {
    std::fs::create_dir_all("build/web").unwrap();
    let drawio = Drawio::read(DRAWIO.as_bytes()).unwrap();
    let mut pages: Vec<(String, Diagram)> = vec![("Widget".to_owned(), widget())];
    pages.push((
        "Circuito".to_owned(),
        drawn(|state| {
            draw_circuit(state);
            draw_script(state);
        }),
    ));
    pages.push(("Fórmula".to_owned(), drawn(|state| _ = add_formula(state, SQUARES))));
    pages.push(("Película".to_owned(), drawn(|state| _ = draw_film(state))));
    pages.push(("Búsqueda".to_owned(), told()));
    let others = drawio.contents().into_iter();
    pages.extend(others.map(|(name, page)| (name, Diagram::clone(&page))));
    let page = web(pages.iter().map(|(name, page)| (name.as_str(), page.clone())).collect());
    std::fs::write("build/web/sample.html", page).unwrap();
}
