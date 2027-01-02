//! What a figure opens, what is only for who draws, and the small map.

use egui::{Key, Modifiers, OutputCommand, pos2, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::sheet::{LinkGoal, PdfSheet, SvgSheet};
use yuragi::core::theme::YuragiTheme;
use yuragi::features::editor::{
    EditorState, ExportKind, ExportLooks, ExportOrder, ExportPart, PageWay, Shape, ShapeKind,
    StillCamera,
};

use crate::helpers::Scene;
use crate::helpers::link_scenes::{ADDRESS, draw_links};

fn looks() -> ExportLooks {
    let texts = AppLanguage::Spanish.texts();
    ExportLooks { theme: YuragiTheme::Light, texts, pack: None, logos: None }
}

fn order(state: &mut EditorState, part: ExportPart) -> ExportOrder {
    state.exporting.open(false);
    state.exporting.part = part;
    let (ids, first) = state.exported_ids();
    let (kind, pages) = (ExportKind::Pdf, state.exported("x"));
    ExportOrder { kind, pages, size: 1.0, is_clear: false, ids, first }
}

#[test]
fn only_addresses_of_the_internet_are_opened() {
    let address = |text: &str| {
        let frame = egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(1.0, 1.0));
        let mut shape = Shape::sample(ShapeKind::Text, frame, Default::default());
        text.clone_into(&mut shape.web);
        shape.address()
    };
    for (text, goal) in [
        ("https://a.mx/b", "https://a.mx/b"),
        (" http://a.mx ", "http://a.mx"),
        ("yuragi.com/guia", "https://yuragi.com/guia"),
        ("mailto:ana@a.mx", "mailto:ana@a.mx"),
        ("HTTPS://A.MX", "HTTPS://A.MX"),
    ] {
        assert_eq!(address(text).as_deref(), Some(goal), "{text}");
    }
    for text in [
        "",
        "  ",
        "hola",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "data:text/html,a.b",
        "https://",
        "ms-msdt:/id",
        "C:\\a.exe",
        "../a.b",
        "a .com",
        "https://a.mx\n.b",
    ] {
        assert_eq!(address(text), None, "{text}");
    }
}

#[test]
fn what_is_for_who_draws_goes_nowhere_else() {
    let mut state = EditorState::default();
    state.set_view(egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0)));
    let [_, _, note] = draw_links(&mut state);
    assert!(state.diagram().shape(note).is_some());
    for part in [ExportPart::Page, ExportPart::Book] {
        let order = order(&mut state, part);
        assert!(order.pages.iter().all(|(_, page)| page.shape(note).is_none()));
    }
    // Nor alone.
    state.select([note]);
    state.exporting.open(true);
    assert!(state.exported("x").iter().all(|(_, page)| page.shapes().is_empty()));
    state.start_test();
    assert!(state.player().unwrap().diagram().shape(note).is_none());
    state.stop_test();
    assert!(state.diagram().shape(note).is_some(), "it is still where it was");
    state.select([note]);
    state.set_private(false);
    assert_eq!(state.diagram().shared().shapes().len(), 3);
}

#[test]
fn the_links_go_to_the_files() {
    let mut state = EditorState::default();
    let [_, plain, _] = draw_links(&mut state);
    let first = state.diagram().page_id();
    state.add_page();
    state.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    let second = state.diagram().page_id();
    let back = state.diagram().shapes()[0].id;
    state.set_link(back, Some(PageWay::Before));
    state.turn_page(-1);
    assert_eq!(state.diagram().page_id(), first);
    state.set_link(plain, Some(PageWay::To(second)));
    let order = order(&mut state, ExportPart::Book);
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("book.pdf");
    StillCamera::write(&order, &looks(), &path, &|_| {}).unwrap();
    let file = std::fs::read(&path).unwrap();
    let count =
        |words: &str| file.windows(words.len()).filter(|part| *part == words.as_bytes()).count();
    assert_eq!(count("/Subtype/Link") + count("/Subtype /Link"), 3);
    // An image of lines has only the ones of the internet.
    let sheet = StillCamera::new(&order, &looks()).sheet("x", &order.pages[0].1).unwrap();
    assert_eq!(sheet.links.len(), 1);
    assert_eq!(sheet.links[0].goal, LinkGoal::Web(ADDRESS.to_owned()));
    let code = SvgSheet::write(&sheet).unwrap();
    assert!(code.contains("<a href=\"https://yuragi.example/guia?a=1&amp;b=2\""), "{code}");
    // A goal that is not in the file is left out, and the file is still made.
    let mut lost = sheet;
    lost.links[0].goal = LinkGoal::Sheet(7);
    assert!(PdfSheet::write(&[lost], "x", "es").is_ok());
}

#[test]
fn to_press_it_opens_the_page() {
    let mut harness = Scene::default().open_links();
    let editor = harness.state_mut().editor_mut();
    editor.start_test();
    harness.run();
    harness.get_by_label_contains("Abre la guía").click();
    let mut opened = Vec::new();
    for _ in 0..4 {
        harness.step();
        let commands = &harness.output().platform_output.commands;
        opened.extend(commands.iter().filter_map(|one| match one {
            OutputCommand::OpenUrl(open) => Some(open.url.clone()),
            _ => None,
        }));
    }
    assert_eq!(opened, [ADDRESS]);
}

#[test]
fn the_map_takes_to_any_part() {
    let mut harness = Scene::default().open_links();
    let words = AppLanguage::English.texts().editor_map;
    let map = |harness: &crate::helpers::AppHarness| {
        let all: Vec<_> = harness.get_all_by_label(words).map(|node| node.rect()).collect();
        all.into_iter().max_by(|one, other| one.width().total_cmp(&other.width())).unwrap()
    };
    let editor = harness.state_mut().editor_mut();
    let middle = editor.camera.view().center();
    editor.camera.zoom_by(3.0, middle);
    harness.run();
    let (place, zoom) = (map(&harness), harness.state().editor().camera.zoom());
    let corner = place.left_top() + vec2(14.0, 14.0);
    harness.hover_at(corner);
    harness.drag_at(corner);
    harness.run();
    harness.drop_at(corner);
    harness.run();
    let editor = harness.state().editor();
    let bounds = editor.diagram().bounds().unwrap();
    let center = editor.camera.center();
    assert!(center.x < bounds.center().x - 50.0 && center.y < bounds.center().y - 50.0);
    assert!((editor.camera.zoom() - zoom).abs() < 0.01, "only the place changes");
    // And it goes away with its keys.
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::N);
    harness.run();
    assert!(!harness.state().editor().shows_map);
}
