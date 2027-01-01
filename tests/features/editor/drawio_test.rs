//! The files of draw.io.

use std::fs;

use egui::{Event, vec2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::errors::Failure;
use yuragi::core::platform::FileKind;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Diagram, DiagramRepository as _, Drawio, FileDiagramRepository, LineStyle, LineWay, Shape,
    ShapeKind, Tip,
};

use crate::helpers::Scene;
use crate::helpers::fake_files::FakeFiles;
use crate::helpers::sample_texts::DRAWIO as SAMPLE;

fn pages() -> Vec<Diagram> {
    let all = Drawio::read(SAMPLE.as_bytes()).unwrap().contents();
    all.into_iter().map(|(_, page)| Diagram::clone(&page)).collect()
}

fn named<'a>(page: &'a Diagram, words: &str) -> &'a Shape {
    let mut shapes = page.shapes().iter();
    shapes.find(|shape| shape.text.starts_with(words)).unwrap_or_else(|| panic!("no {words}"))
}

#[test]
fn every_page_comes_with_its_name() {
    let diagram = Drawio::read(SAMPLE.as_bytes()).unwrap();
    let names: Vec<_> = diagram.pages().into_iter().map(|page| page.name).collect();
    assert_eq!(names, ["Proceso", "Clases"], "one of them is packed");
}

#[test]
fn each_figure_is_the_one_that_it_was() {
    let page = &pages()[0];
    for (words, kind, swatch) in [
        ("Solicitud", ShapeKind::Ellipse, YuragiSwatch::Green),
        ("Revisar", ShapeKind::Rounded, YuragiSwatch::Blue),
        ("¿Está", ShapeKind::Diamond, YuragiSwatch::Amber),
        ("Rechazar", ShapeKind::Rectangle, YuragiSwatch::Crimson),
        ("Base", ShapeKind::Cylinder, YuragiSwatch::Paper),
        ("Con datos", ShapeKind::Hexagon, YuragiSwatch::Ink),
    ] {
        let shape = named(page, words);
        assert_eq!((shape.kind, shape.swatch), (kind, swatch), "{words}");
    }
    assert_eq!(named(page, "Revisar").text, "Revisar\ndatos & firma");
    assert_eq!(named(page, "Revisar").frame.size(), vec2(140.0, 60.0));
    // What is in a group says where it is from its corner.
    let (one, two) = (named(page, "Uno"), named(page, "Dos"));
    assert_eq!(two.frame.min, egui::pos2(200.0, 340.0));
    assert!(one.group.is_some() && one.group == two.group);
    // The line that joins nothing is a drawing.
    assert!(page.shapes().iter().any(|shape| shape.kind == ShapeKind::Drawing));
}

#[test]
fn the_lines_keep_their_look() {
    let page = &pages()[0];
    assert_eq!(page.connectors().len(), 4);
    let look = |from: &str, to: &str| {
        let (from, to) = (named(page, from).id, named(page, to).id);
        let one = page.connectors().iter().find(|one| one.from == from && one.to == to);
        one.unwrap().look.clone()
    };
    let no = look("¿Está", "Rechazar");
    assert_eq!((no.words.as_str(), no.line, no.way), ("No", LineStyle::Dashed, LineWay::Square));
    let yes = look("¿Está", "Base");
    assert_eq!((yes.words.as_str(), yes.way), ("Sí", LineWay::Straight));
    assert_eq!(yes.end, Some(Tip::Triangle));
}

#[test]
fn a_box_with_rows_is_one_class() {
    let page = &pages()[1];
    let class = named(page, "Pedido");
    assert_eq!(class.kind, ShapeKind::Class);
    assert_eq!(class.text, "Pedido\n--\n+ total: f64\n--\n+ pagar()");
    assert_eq!(named(page, "Cliente").kind, ShapeKind::Package);
    // It was joined to one of its rows.
    let line = &page.connectors()[0];
    assert_eq!((line.from, line.to), (class.id, named(page, "Dentro").id));
    assert_eq!((line.look.start, line.look.end), (Tip::One, Some(Tip::ZeroOrMany)));
}

#[test]
fn a_file_that_is_another_thing_is_said() {
    for wrong in ["", "<html/>", "<mxfile>", "<mxfile><diagram>###</diagram></mxfile>"] {
        assert_eq!(Drawio::read(wrong.as_bytes()), Err(Failure::Unreadable), "{wrong}");
    }
}

#[test]
fn a_picture_with_its_diagram_inside_is_opened() {
    let escaped = SAMPLE.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" content="{escaped}"></svg>"#);
    assert_eq!(Drawio::read(svg.as_bytes()).unwrap().pages().len(), 2);
    let text: String = SAMPLE.bytes().map(|byte| format!("%{byte:02X}")).collect();
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let content = [b"mxfile\0", text.as_bytes()].concat();
    png.extend(u32::try_from(content.len()).unwrap().to_be_bytes());
    png.extend(b"tEXt");
    png.extend(content);
    png.extend([0; 4]);
    assert_eq!(Drawio::read(&png).unwrap().pages().len(), 2);
    for (name, kind) in [
        ("plan.drawio", FileKind::Diagram),
        ("plan.drawio.png", FileKind::Diagram),
        ("plan.png", FileKind::Picture),
        ("plan 1.2.png", FileKind::Picture),
    ] {
        assert_eq!(FileKind::of(name.as_ref()), Some(kind), "{name}");
    }
}

#[test]
fn the_file_of_the_other_tool_is_never_written() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("process.drawio");
    fs::write(&path, SAMPLE).unwrap();
    let opened = FileDiagramRepository::new(None).open(&path).unwrap();
    assert_eq!(opened.pages().len(), 2);

    let files = FakeFiles::default();
    files.files.borrow_mut().insert(path.clone(), opened);
    files.will_choose_file("process.yuragi");
    let mut harness = Scene::default().open_files(files.clone());
    let ctx = harness.ctx.clone();
    harness.state_mut().open_file(&ctx, path.clone());
    harness.run();
    assert!(!harness.state().editor().diagram().shapes().is_empty());
    assert_eq!(harness.state().document().name(), None);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::S);
    harness.run();
    assert_eq!(*files.proposed.borrow(), ["process"]);
    assert!(files.files.borrow().contains_key(std::path::Path::new("process.yuragi")));
}

#[test]
fn what_was_copied_there_is_pasted_here() {
    let mut harness = Scene::default().open_editor();
    let start = SAMPLE.find("<mxGraphModel").unwrap();
    let end = SAMPLE.find("</mxGraphModel>").unwrap() + "</mxGraphModel>".len();
    let copied: String = SAMPLE[start..end].bytes().map(|byte| format!("%{byte:02X}")).collect();
    harness.event(Event::Paste(copied));
    harness.run();
    assert!(harness.query_all_by_label_contains("Solicitud").next().is_some());
}
