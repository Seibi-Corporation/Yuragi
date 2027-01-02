//! Colors, sizes, times and words have a name, in `core/theme` and `arb/`.

use crate::helpers::source_files::{SourceFile, source_files};

/// Zero, one, a half and two are arithmetic, not sizes.
const ARITHMETIC: [&str; 4] = ["0.0", "1.0", "0.5", "2.0"];
const FORBIDDEN: [&str; 10] = [
    "from_rgb(",
    "from_rgba_premultiplied(",
    "from_gray",
    "from_hex",
    "from_black_alpha",
    "from_white_alpha",
    "Color32::WHITE",
    "Color32::BLACK",
    "FontId::new",
    "FontId::proportional",
];

/// Where the numbers live: the theme, and the shape of each movement or figure, which is
/// made of nothing else. The standards of a video, a formula, an
/// SVG and a PDF are numbers and names too.
const HAS_NUMBERS: [&str; 25] = [
    "src/core/theme/",
    "src/core/motion/",
    "src/core/video/",
    "src/core/sheet/",
    "src/features/editor/data/services/recipes/",
    "src/features/editor/data/services/tricks/",
    "src/features/editor/data/services/examples/",
    "src/features/editor/data/services/demos/",
    "src/features/editor/data/services/cube_pack/",
    "src/features/editor/data/services/stories/",
    "src/features/editor/data/services/tales/",
    "src/features/editor/data/services/techs/",
    "src/features/editor/data/services/pictures/",
    "src/features/editor/data/services/circuits/",
    "src/features/editor/data/services/compiling/",
    "src/features/editor/data/services/drawio/",
    "src/features/editor/data/services/math/",
    "src/features/editor/data/services/svg/",
    "src/features/editor/data/services/cube_skins/",
    "src/features/editor/data/services/chip_figures.rs",
    "src/features/editor/data/services/electric_figures.rs",
    "src/features/editor/data/services/noise_maker.rs",
    "src/features/editor/data/services/outline.rs",
    "src/features/editor/data/services/pulse_finder.rs",
    "src/features/editor/data/services/skin_maker.rs",
];

/// The texts of other tools, that bring their own words and signs.
const OTHER_TOOLS: [&str; 3] = [
    "src/features/editor/data/services/mermaid.rs",
    "src/features/editor/data/services/reading/",
    "src/features/editor/data/services/tables/",
];
/// The only ones of Mermaid that have large letters.
const MERMAID: [&str; 3] = ["classDiagram\\n", "LR", "TD"];

fn drawn_code() -> Vec<SourceFile> {
    source_files("src")
        .into_iter()
        .filter(|file| !HAS_NUMBERS.iter().any(|folder| file.path.starts_with(folder)))
        .filter(|file| !file.text.starts_with("// GENERATED"))
        .collect()
}

fn code_lines(file: &SourceFile) -> impl Iterator<Item = (usize, &str)> {
    file.text
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line.split("//").next().unwrap_or_default()))
}

#[test]
fn colors_and_fonts_come_from_the_theme() {
    for file in drawn_code() {
        for (number, line) in code_lines(&file) {
            for word in FORBIDDEN {
                assert!(!line.contains(word), "{}:{number} uses {word}", file.path);
            }
        }
    }
}

#[test]
fn sizes_and_times_come_from_the_theme() {
    for file in drawn_code() {
        for (number, line) in code_lines(&file) {
            for literal in decimals(line) {
                let literal = literal.trim_end_matches("_f32").to_owned();
                let allowed = ARITHMETIC.contains(&literal.as_str());
                assert!(allowed, "{}:{number} has the number {literal}", file.path);
            }
        }
    }
}

#[test]
fn words_come_from_the_texts() {
    for file in drawn_code() {
        for (number, line) in code_lines(&file)
            .filter(|(_, line)| !line.contains("#[serde") && !line.contains("reason = "))
        {
            for text in line.split('"').skip(1).step_by(2) {
                let is_a_name = !text.starts_with(|c: char| c.is_ascii_digit())
                    && text
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_.-".contains(c));
                // Signs like `-->` say nothing to a person, in any language.
                let is_a_sign = !text.contains(|c: char| c.is_alphabetic())
                    && text.contains(|c: char| c.is_ascii_punctuation());
                let is_of_others = OTHER_TOOLS.iter().any(|tools| file.path.starts_with(tools))
                    && (MERMAID.contains(&text) || !text.contains(|c: char| c.is_uppercase()));
                assert!(
                    is_a_name || is_a_sign || is_of_others || text == "\\n"
                        // An address, cut where a comment would begin.
                        || text == "https:",
                    "{}:{number} has the text \"{text}\"",
                    file.path
                );
            }
        }
    }
}

/// The decimal numbers of a line: `add_space(8.0)` has `8.0`.
fn decimals(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut current = String::new();
    for letter in line.chars().chain(std::iter::once(' ')) {
        if letter.is_ascii_alphanumeric() || letter == '.' || letter == '_' {
            current.push(letter);
            continue;
        }
        let is_number = current.starts_with(|c: char| c.is_ascii_digit());
        if is_number && current.contains('.') && !current.contains("..") {
            found.push(current.clone());
        }
        current.clear();
    }
    found
}

#[test]
fn the_rule_sees_what_it_should() {
    assert_eq!(decimals("ui.add_space(8.0);"), ["8.0"]);
    assert_eq!(decimals("place.0 * 12.5, [1..3]"), ["12.5"]);
}
