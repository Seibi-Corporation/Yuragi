//! The window that exports the drawing.

use std::path::{Path, PathBuf};

use egui::{Key, Modifiers, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::core::platform::Chosen;
use yuragi::features::editor::{EditorState, ExportKind, ExportOrder, ExportPart, ShapeKind};

use crate::helpers::fake_files::FakeFiles;
use crate::helpers::{AppHarness, Scene};

fn open(files: &FakeFiles) -> AppHarness {
    let scene = Scene { language: AppLanguage::Spanish, ..Scene::default() };
    let mut harness = scene.open_files(files.clone());
    harness.get_by_label(AppLanguage::Spanish.texts().welcome_start).click();
    harness.run();
    let editor = harness.state_mut().editor_mut();
    editor.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    editor.add_shape(ShapeKind::Ellipse, pos2(300.0, 0.0));
    editor.select([]);
    harness.run();
    harness
}

fn wait_for(harness: &mut AppHarness, path: &Path) {
    for _ in 0..200 {
        harness.step();
        if path.exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("nobody wrote {}", path.display());
}

#[test]
fn the_keyboard_is_enough_to_export() {
    let folder = tempfile::tempdir().expect("a folder");
    let path: PathBuf = folder.path().join("flow.svg");
    let files = FakeFiles::default();
    files.will_choose(Chosen::File(path.clone()));
    let mut harness = open(&files);
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::E);
    harness.run();
    harness.get_by_label("SVG").focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert!(harness.query_by_label("Lo seleccionado").is_none(), "nothing is selected");
    harness.get_by_label("Elegir dónde guardarlo").click();
    harness.run();
    wait_for(&mut harness, &path);
    assert_eq!(*files.proposed.borrow(), ["Diagrama de Yuragi"]);
    harness.run();
    assert!(harness.query_by_label_contains("flow.svg está listo").is_some());
}

#[test]
fn only_what_is_selected_goes_out() {
    let mut harness = open(&FakeFiles::default());
    let editor = harness.state_mut().editor_mut();
    let first = editor.diagram().shapes()[0].id;
    editor.select([first]);
    harness.get_by_label("Exportar").click();
    harness.run();
    assert!(harness.query_by_label("Lo seleccionado").is_some());
    let editor = harness.state().editor();
    assert_eq!(editor.exporting.part, ExportPart::Selection);
    assert_eq!(editor.exported("x")[0].1.shapes().len(), 1);
    harness.get_by_label("Esta página").click();
    harness.run();
    assert_eq!(harness.state().editor().exported("x")[0].1.shapes().len(), 2);
}

#[test]
fn every_page_has_its_name() {
    let mut state = EditorState::default();
    state.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    state.add_page();
    state.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    state.name_page(1, "Costos/2027");
    state.exporting.part = ExportPart::Book;
    let names: Vec<_> = state.exported("Plan").into_iter().map(|(name, _)| name).collect();
    assert_eq!(names, ["Plan 1", "Plan - Costos/2027"]);
    state.exporting.part = ExportPart::Page;
    let pages = state.exported("Plan");
    assert_eq!(pages.len(), 1);
    state.exporting.want(ExportOrder {
        kind: ExportKind::Png,
        pages,
        size: 1.0,
        ..ExportOrder::default()
    });
    let (_, name) = state.exporting.take_wish().expect("a wish");
    assert_eq!(name, "Plan - Costos 2027", "no folder comes from a name");
    assert!(state.exporting.take_wish().is_none());
}

#[test]
fn a_copy_goes_to_the_clipboard() {
    let mut harness = open(&FakeFiles::default());
    harness.state_mut().editor_mut().open_export();
    harness.run();
    harness.get_by_label("Copiar imagen").click();
    for _ in 0..200 {
        harness.step();
        if harness.state().editor().exporting.copied().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    harness.run();
    assert!(harness.query_by_label_contains("Imagen copiada").is_some());
}
