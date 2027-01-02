//! Tables of other programs, and the figures that follow them.

use std::fs;

use yuragi::core::errors::Failure;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{DiagramFile, EditorState, ObjectId, ShapeKind, Source, Table};

use crate::helpers::hostile::{Chance, spoil_bytes, tries};
use crate::helpers::table_scenes::{SHEET, draw_machines, follow, workbook};

fn level(state: &EditorState, id: ObjectId) -> f32 {
    state.diagram().shape(id).unwrap().level
}

#[test]
fn a_workbook_is_read_by_its_sheets() {
    let bytes = fs::read(workbook()).unwrap();
    let table = Table::read(&bytes, SHEET).unwrap();
    assert_eq!(table.sheets, ["Portada", SHEET]);
    assert_eq!(table.columns, ["Nombre", "Avance", "Estado", "Nota"]);
    assert_eq!(table.rows.len(), 4);
    assert_eq!(table.rows[1], ["Torno", "0.4", "amarillo", "Falta aceite"]);
    // One that is not there is the first one.
    assert_eq!(Table::read(&bytes, "x").unwrap().sheet, "Portada");
}

#[test]
fn a_table_of_an_old_program_has_its_accents() {
    // As Excel writes it in Windows: with semicolons, and a byte each letter.
    let text = "Nombre;Nivel\r\n\"Cami\u{f3}n; rojo\";1.250,5\r\n";
    let bytes: Vec<u8> = text.chars().map(|one| one as u8).collect();
    let table = Table::read(&bytes, "").unwrap();
    assert_eq!(table.columns, ["Nombre", "Nivel"]);
    assert_eq!(table.rows, [["Camión; rojo", "1.250,5"]]);
    assert_eq!(Table::read(b"", ""), Err(Failure::NoTable));
    assert_eq!(Table::read(b"PK\x03\x04 nothing", ""), Err(Failure::NoTable));
}

#[test]
fn a_spoiled_workbook_never_breaks_it() {
    let bytes = fs::read(workbook()).unwrap();
    let mut chance = Chance::new(11);
    for _ in tries(300) {
        let _ = Table::read(&spoil_bytes(&bytes, &mut chance), SHEET);
    }
}

#[test]
fn the_figures_take_their_row() {
    let mut state = EditorState::default();
    let ids = draw_machines(&mut state);
    let plain = state.add_shape(ShapeKind::Rectangle, egui::pos2(400.0, 0.0));
    let bytes = fs::read(workbook()).unwrap();
    let table = Table::read(&bytes, SHEET).unwrap();
    let source = table.guess("x.xlsx");
    assert_eq!(source.name, "Nombre");
    assert_eq!(source.level.as_deref(), Some("Avance"));
    assert_eq!(source.color.as_deref(), Some("Estado"));
    assert_eq!(source.words, None);
    let mut diagram = state.diagram().clone();
    let dressed = table.dress(&mut diagram, &source);
    assert_eq!((dressed.found, dressed.rows), (3, 4));
    let look = |id: ObjectId| {
        let shape = diagram.shape(id).unwrap();
        (shape.level.round(), shape.swatch)
    };
    assert_eq!(look(ids[0]), (85.0, YuragiSwatch::Green));
    assert_eq!(look(ids[1]), (40.0, YuragiSwatch::Amber));
    assert_eq!(look(ids[2]), (10.0, YuragiSwatch::Crimson));
    assert_eq!(diagram.shape(plain), state.diagram().shape(plain));
    // Its words change, and the next time it is still found.
    let words = Source { words: Some("Nota".to_owned()), ..source };
    table.dress(&mut diagram, &words);
    assert_eq!(diagram.shape(ids[1]).unwrap().text, "Falta aceite");
    assert_eq!(table.dress(&mut diagram, &words).found, 3);
}

#[test]
fn numbers_are_read_as_people_write_them() {
    let mut state = EditorState::default();
    let [id, ..] = draw_machines(&mut state);
    for (cell, other, goal) in [
        ("45%", "10%", 45.0),
        ("0.45", "0.1", 45.0),
        ("0,45", "0,1", 45.0),
        ("$1,500.00", "$3,000.00", 50.0),
        ("1.500,50", "3.001,00", 50.0),
        ("-5", "50", 0.0),
    ] {
        let text = format!("name\tlevel\nPrensa\t{cell}\nTorno\t{other}\n");
        let table = Table::read(text.as_bytes(), "").unwrap();
        let mut diagram = state.diagram().clone();
        table.dress(&mut diagram, &table.guess("x"));
        let level = diagram.shape(id).unwrap().level;
        assert!((level - goal).abs() < 0.1, "{cell}: {level}");
    }
}

#[test]
fn a_change_in_the_file_comes_by_itself() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("machines.csv");
    fs::write(&path, "nombre,nivel\nPrensa,20\nTorno,100\n").unwrap();
    let mut state = EditorState::default();
    let [id, ..] = draw_machines(&mut state);
    state.bring_table(&path);
    follow(&mut state, 0.0, |state| (level(state, id) - 20.0).abs() < 0.1);
    // Also in what is used at that moment.
    state.start_test();
    fs::write(&path, "nombre,nivel\nPrensa,70\nTorno,100\n").unwrap();
    let later = fs::File::options().write(true).open(&path).unwrap();
    later.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(9)).unwrap();
    follow(&mut state, 60.0, |state| (level(state, id) - 70.0).abs() < 0.1);
    let used = state.player().unwrap().diagram().shape(id).unwrap().level;
    assert!((used - 70.0).abs() < 0.1, "{used}");
    // When it goes away, the last values stay.
    fs::remove_file(&path).unwrap();
    follow(&mut state, 120.0, |state| state.live.failure.is_some());
    assert!((level(&state, id) - 70.0).abs() < 0.1);
}

#[test]
fn the_table_of_somebody_else_waits_for_a_yes() {
    let mut state = EditorState::default();
    draw_machines(&mut state);
    state.bring_table(&workbook());
    let text = serde_json::to_string(&DiagramFile::from_diagram(state.diagram())).unwrap();
    let draft = serde_json::from_str::<DiagramFile>(&text).unwrap().into_draft().unwrap();
    assert!(draft.diagram.source.is_some());
    let mut other = EditorState::default();
    other.replace(draft.diagram);
    assert!(!other.is_live());
    let ctx = egui::Context::default();
    for now in 0..5 {
        other.follow_table(&ctx, f64::from(now) * 10.0);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(other.live.table().is_none(), "nobody said yes");
    other.allow_table();
    follow(&mut other, 99.0, |state| state.live.table().is_some());
    // And it never goes to what is exported.
    assert!(other.diagram().shared().source.is_none());
}
