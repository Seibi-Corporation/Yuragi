//! Drawings of the tests, with the names that a pack of logos has. They look
//! like no logo.

use std::fs::File;
use std::io::{Cursor, Write as _};
use std::path::{Path, PathBuf};

use yuragi::features::editor::LogoPack;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

const BLACK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M2 2h20v6H2zM2 12h12v10H2z"/></svg>"#;
const COLORS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#2f8f6b" d="M2 2h12v20H2z"/><path fill="#d9a400" d="M14 8h8v14h-8z"/></svg>"##;

const LIST: &str =
    r#"[{"title":"Node.js","hex":"5FA04E","slug":"nodedotjs"},{"title":"C++","hex":"wrong"}]"#;

pub const FILES: [(&str, &str); 7] = [
    ("pack/data/simple-icons.json", LIST),
    ("icons/nodedotjs.svg", BLACK),
    ("icons/cplusplus.svg", BLACK),
    ("python/python-original.svg", COLORS),
    ("python/python-line.svg", BLACK),
    ("icons/amazonwebservices.svg", COLORS),
    ("readme.txt", "words"),
];

fn packed() -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in FILES {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

pub fn logos() -> LogoPack {
    LogoPack::read(Cursor::new(packed())).unwrap()
}

pub fn logos_file(folder: &Path) -> PathBuf {
    let path = folder.join("logos.zip");
    File::create(&path).unwrap().write_all(&packed()).unwrap();
    path
}
