//! app -> features -> core, small files, and no crash on purpose.

use crate::helpers::source_files::source_files;

const LONGEST_FILE: usize = 300;
const WIDGET_FOLDERS: [&str; 11] = [
    "blocks", "cameras", "drawing", "fields", "motion", "names", "painters", "panels", "shelf",
    "windows", "written",
];
/// More files than these in a folder, and nobody finds anything.
const MOST_WIDGETS: usize = 32;

#[test]
fn core_knows_nothing_above_it() {
    for file in source_files("src/core") {
        for layer in ["crate::features", "crate::app"] {
            assert!(!file.text.contains(layer), "{} uses {layer}", file.path);
        }
    }
}

#[test]
fn a_feature_never_uses_another_one() {
    for file in source_files("src/features") {
        for layer in ["crate::features", "crate::app"] {
            assert!(!file.text.contains(layer), "{} uses {layer}", file.path);
        }
    }
}

#[test]
fn every_file_has_one_job() {
    for folder in ["src", "tests", "tools"] {
        for file in source_files(folder) {
            let lines = file.text.lines().count();
            let generated = file.text.starts_with("// GENERATED");
            assert!(generated || lines <= LONGEST_FILE, "{} has {lines} lines", file.path);
        }
    }
}

#[test]
fn features_keep_their_shape() {
    for file in source_files("src/features") {
        let parts: Vec<_> = file.path.split('/').skip(3).collect();
        let known = match parts.as_slice() {
            [] | ["mod.rs"] => true,
            // The diagrams are a crate of their own, that knows nothing of a window.
            ["yuragi_diagrams.rs"] => true,
            ["data" | "ui", "mod.rs"] => true,
            ["data", folder, _] => ["models", "repositories", "services"].contains(folder),
            // One animation, one kind of text and one way to put in order in each file.
            [
                "data",
                "services",
                "recipes" | "reading" | "arrange" | "tricks" | "examples" | "demos" | "cubes"
                | "stories" | "tales" | "techs" | "pictures" | "cube_pack" | "cube_skins"
                | "circuits" | "compiling" | "drawio" | "math" | "tables" | "svg",
                _,
            ] => true,
            ["ui", folder, _] => ["screens", "state", "widgets"].contains(folder),
            // Many widgets go in folders, by what they are for.
            ["ui", "widgets", folder, _] => WIDGET_FOLDERS.contains(folder),
            _ => false,
        };
        assert!(known, "{} is out of place", file.path);
    }
}

#[test]
fn no_folder_of_widgets_is_a_heap() {
    for folder in WIDGET_FOLDERS {
        let path = format!("src/features/editor/ui/widgets/{folder}");
        let count = source_files(&path).len();
        assert!((1..=MOST_WIDGETS).contains(&count), "{path} has {count} files");
    }
}
