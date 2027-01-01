//! Merges `arb/<feature>/<feature>_<locale>.arb` into one file per language and
//! writes `yuragi_texts.rs`, the only way the app reads a text.

mod checks;
mod generator;

use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

/// The languages of the app. English is the template of the others.
pub const LOCALES: [&str; 15] =
    ["en", "es", "pt", "fr", "it", "de", "ca", "nl", "pl", "ru", "tr", "id", "ja", "zh", "ko"];
/// The first ones are always whole. In the others, what is missing is said in
/// English until somebody translates it.
pub const WHOLE: usize = 2;

/// Every problem found, so they can be fixed in one go.
pub type Problems = Vec<String>;

/// One text in every language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub key: String,
    pub description: String,
    pub placeholders: Vec<String>,
    /// In the order of [`LOCALES`].
    pub texts: Vec<String>,
}

/// The texts of the whole app, already checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merged {
    pub entries: Vec<Entry>,
    /// The language and the name of each text that is still in English.
    pub missing: Vec<(&'static str, String)>,
}

impl Merged {
    /// The three generated files: name and content.
    #[must_use]
    pub fn files(&self) -> Vec<(String, String)> {
        let mut files: Vec<_> = LOCALES
            .iter()
            .enumerate()
            .map(|(index, locale)| {
                let name = format!("app_{locale}.arb");
                (name, generator::arb(&self.entries, index, locale))
            })
            .collect();
        files.push(("yuragi_texts.rs".into(), generator::rust(&self.entries)));
        files
    }

    /// Writes the generated files next to the `arb` folder.
    pub fn write_to(&self, folder: &Path) -> Result<(), Problems> {
        for (name, content) in self.files() {
            fs::write(folder.join(&name), content)
                .map_err(|error| vec![format!("{name}: {error}")])?;
        }
        Ok(())
    }
}

/// Reads and checks every feature folder: `common` first, then A to Z.
pub fn merge(arb: &Path) -> Result<Merged, Problems> {
    let mut entries = Vec::new();
    let mut problems = Vec::new();
    let mut missing = Vec::new();
    for feature in features(arb)? {
        let folder = arb.join(&feature);
        problems.extend(checks::unexpected_files(&folder, &feature));
        let mut maps = Vec::new();
        for (index, locale) in LOCALES.into_iter().enumerate() {
            let path = folder.join(format!("{feature}_{locale}.arb"));
            if index >= WHOLE && !path.exists() {
                maps.push(Map::from_iter([("@@locale".to_owned(), locale.into())]));
                continue;
            }
            match read(&path) {
                Ok(map) => maps.push(map),
                Err(problem) => problems.push(problem),
            }
        }
        if maps.len() == LOCALES.len() {
            checks::read_entries(&feature, &maps, &mut entries, &mut missing, &mut problems);
        }
    }
    problems.extend(checks::repeated_keys(&entries));
    if problems.is_empty() { Ok(Merged { entries, missing }) } else { Err(problems) }
}

fn features(arb: &Path) -> Result<Vec<String>, Problems> {
    let read = fs::read_dir(arb).map_err(|error| vec![format!("{}: {error}", arb.display())])?;
    let mut names = Vec::new();
    let mut loose = Vec::new();
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() {
            names.push(name);
        } else {
            loose.push(format!("{name}: every file goes in the folder of its feature"));
        }
    }
    if !loose.is_empty() {
        return Err(loose);
    }
    names.sort_by_key(|name| (name != "common", name.clone()));
    Ok(names)
}

fn read(path: &Path) -> Result<Map<String, Value>, String> {
    let text = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))
}
