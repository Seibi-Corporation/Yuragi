//! The texts of `arb/` are complete, and the generated files follow them.

use std::fs;
use std::path::Path;

const FOLDER: &str = "src/core/l10n";

#[test]
fn the_texts_are_right_and_the_generated_files_up_to_date() {
    let merged = merge_arb::merge(&Path::new(FOLDER).join("arb")).unwrap_or_else(|problems| {
        panic!("{}", problems.join("\n"));
    });
    for (name, content) in merged.files() {
        let stored = fs::read_to_string(Path::new(FOLDER).join(&name)).unwrap();
        assert!(stored == content, "{name} is old: run `cargo run -p merge_arb`");
    }
}

fn problems_of(english: &str, spanish: &str) -> String {
    let folder = tempfile::tempdir().unwrap();
    let feature = folder.path().join("menu");
    fs::create_dir(&feature).unwrap();
    fs::write(feature.join("menu_en.arb"), format!(r#"{{"@@locale":"en",{english}}}"#)).unwrap();
    fs::write(feature.join("menu_es.arb"), format!(r#"{{"@@locale":"es",{spanish}}}"#)).unwrap();
    merge_arb::merge(folder.path()).err().unwrap_or_default().join("\n")
}

#[test]
fn a_mistake_in_a_text_is_caught() {
    let good = r#""menuOpen":"Open","@menuOpen":{"description":"Opens a file"}"#;
    assert_eq!(problems_of(good, r#""menuOpen":"Abrir""#), "");
    assert!(problems_of(good, r#""menuClose":"Cerrar""#).contains("has no text"));
    assert!(problems_of(good, r#""menuOpen":"Abrir {name}""#).contains("placeholders"));
    let undescribed = r#""menuOpen":"Open""#;
    assert!(problems_of(undescribed, r#""menuOpen":"Abrir""#).contains("description"));
    let misplaced = r#""saveNow":"Save","@saveNow":{"description":"Saves"}"#;
    assert!(problems_of(misplaced, r#""saveNow":"Guardar""#).contains("start with"));
}
