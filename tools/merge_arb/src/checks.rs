//! The rules every text follows.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

use crate::{Entry, LOCALES, WHOLE};

type Arb = Map<String, Value>;

/// Files that are not one of the languages of this feature.
pub fn unexpected_files(folder: &Path, feature: &str) -> Vec<String> {
    let expected: Vec<_> = LOCALES.iter().map(|locale| format!("{feature}_{locale}.arb")).collect();
    let Ok(read) = fs::read_dir(folder) else {
        return vec![format!("{}: cannot be read", folder.display())];
    };
    read.flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| !expected.contains(name))
        .map(|name| format!("{feature}/{name}: only {} go here", expected.join(", ")))
        .collect()
}

/// Turns the languages of one feature into entries, noting every problem.
pub fn read_entries(
    feature: &str,
    maps: &[Arb],
    entries: &mut Vec<Entry>,
    missing: &mut Vec<(&'static str, String)>,
    problems: &mut Vec<String>,
) {
    let template = &maps[0];
    for (index, map) in maps.iter().enumerate() {
        let locale = LOCALES[index];
        if map.get("@@locale").and_then(Value::as_str) != Some(locale) {
            problems.push(format!("{feature}_{locale}: \"@@locale\" must be \"{locale}\""));
        }
        for key in keys(map).filter(|key| !template.contains_key(*key)) {
            problems.push(format!("{feature}_{locale}: \"{key}\" is not in English"));
        }
    }
    for key in keys(template) {
        let left = maps.iter().zip(LOCALES).skip(WHOLE).filter(|(map, _)| !map.contains_key(key));
        missing.extend(left.map(|(_, locale)| (locale, key.clone())));
        match entry(feature, key, maps) {
            Ok(entry) => entries.push(entry),
            Err(found) => problems.extend(found),
        }
    }
}

/// Keys used by more than one feature: they belong in `common`.
pub fn repeated_keys(entries: &[Entry]) -> Vec<String> {
    let mut count = BTreeMap::new();
    for entry in entries {
        *count.entry(entry.key.as_str()).or_insert(0) += 1;
    }
    count
        .into_iter()
        .filter(|(_, times)| *times > 1)
        .map(|(key, _)| format!("\"{key}\" is repeated: move it to common"))
        .collect()
}

fn keys(map: &Arb) -> impl Iterator<Item = &String> {
    map.keys().filter(|key| !key.starts_with('@'))
}

fn entry(feature: &str, key: &str, maps: &[Arb]) -> Result<Entry, Vec<String>> {
    let mut problems = Vec::new();
    if !key.starts_with(feature) || !key.chars().all(|c| c.is_ascii_alphanumeric()) {
        problems.push(format!("\"{key}\" must be camelCase and start with \"{feature}\""));
    }
    let about = maps[0].get(&format!("@{key}"));
    let description = about.and_then(|about| about["description"].as_str()).unwrap_or_default();
    if description.trim().is_empty() {
        problems.push(format!("{feature}_en: \"{key}\" needs a description"));
    }
    let declared: Vec<String> = about
        .and_then(|about| about["placeholders"].as_object())
        .map(|map| map.keys().cloned().collect())
        .unwrap_or_default();
    let mut texts = Vec::new();
    for (index, (map, locale)) in maps.iter().zip(LOCALES).enumerate() {
        let map = if index >= WHOLE && !map.contains_key(key) { &maps[0] } else { map };
        let text = map.get(key).and_then(Value::as_str).unwrap_or_default();
        if text.trim().is_empty() {
            problems.push(format!("{feature}_{locale}: \"{key}\" has no text"));
        } else if sorted(placeholders(text)) != sorted(declared.clone()) {
            problems.push(format!("{feature}_{locale}: \"{key}\" does not use its placeholders"));
        }
        texts.push(text.to_owned());
    }
    if problems.is_empty() {
        Ok(Entry {
            key: key.into(),
            description: description.into(),
            placeholders: declared,
            texts,
        })
    } else {
        Err(problems)
    }
}

/// The names between braces: `"{count} shapes"` has `count`. Braces with
/// anything else are words, as in the examples of code.
fn placeholders(text: &str) -> Vec<String> {
    text.split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}'))
        .filter(|(name, _)| name.chars().all(char::is_alphanumeric) && !name.is_empty())
        .map(|(name, _)| name.into())
        .collect()
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names.dedup();
    names
}
