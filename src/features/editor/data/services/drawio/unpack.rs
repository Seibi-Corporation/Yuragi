use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use miniz_oxide::inflate::decompress_to_vec_with_limit;
use usvg::roxmltree::{Document, ParsingOptions};

/// No page is this long: it would be made to fill the memory.
const MOST_BYTES: usize = 64 << 20;
const MOST_PAGES: usize = 200;
const PNG_START: &[u8] = b"\x89PNG\r\n\x1a\n";
const PNG_TEXT: &[u8] = b"tEXt";
const PNG_KEY: &[u8] = b"mxfile\0";

/// The text of a file of draw.io: alone, copied from it, or inside a picture
/// that it exported.
pub(super) fn document(bytes: &[u8]) -> Option<String> {
    if bytes.starts_with(PNG_START) {
        return in_png(bytes);
    }
    let text = std::str::from_utf8(bytes).ok()?.trim_start_matches('\u{feff}').trim();
    if text.starts_with("%3C") {
        return Some(decoded(text)).filter(|text| is_its(text));
    }
    let start = text.get(..text.len().min(4096)).unwrap_or(text);
    if start.contains("<svg") && start.contains("mxfile") {
        let document = parse(text)?;
        let inside = document.root_element().attribute("content")?;
        return Some(inside.to_owned()).filter(|text| is_its(text));
    }
    is_its(text).then(|| text.to_owned())
}

fn is_its(text: &str) -> bool {
    let tags = text.split('<').skip(1);
    // After what every file of its kind can begin with.
    let mut tags = tags.filter(|tag| !tag.starts_with(['?', '!']));
    tags.next().is_some_and(|tag| tag.starts_with("mxfile") || tag.starts_with("mxGraphModel"))
}

pub(super) fn parse(text: &str) -> Option<Document<'_>> {
    let way = ParsingOptions { allow_dtd: false, ..ParsingOptions::default() };
    Document::parse_with_options(text, way).ok()
}

/// The name of each page, and what it has.
pub(super) fn pages(text: &str) -> Option<Vec<(String, String)>> {
    let document = parse(text)?;
    let root = document.root_element();
    if root.has_tag_name("mxGraphModel") {
        return Some(vec![(String::new(), text.to_owned())]);
    }
    let diagrams = root.children().filter(|node| node.has_tag_name("diagram"));
    let pages = diagrams.take(MOST_PAGES).map(|page| {
        let name = page.attribute("name").unwrap_or_default().to_owned();
        let model = page.children().find(|node| node.has_tag_name("mxGraphModel"));
        let content = match model {
            Some(model) => text.get(model.range())?.to_owned(),
            None => inflated(page.text().unwrap_or_default())?,
        };
        Some((name, content))
    });
    pages.collect()
}

/// The pages can be packed: in letters, and under them made small.
fn inflated(text: &str) -> Option<String> {
    let letters: String = text.chars().filter(|letter| !letter.is_whitespace()).collect();
    if letters.is_empty() {
        return Some("<mxGraphModel/>".to_owned());
    }
    let packed = STANDARD.decode(letters).ok()?;
    let bytes = decompress_to_vec_with_limit(&packed, MOST_BYTES).ok()?;
    Some(decoded(std::str::from_utf8(&bytes).ok()?))
}

/// A text whose signs are written as `%3C`.
fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let (mut out, mut at) = (Vec::with_capacity(bytes.len()), 0);
    while let Some(byte) = bytes.get(at) {
        let code = (*byte == b'%').then(|| text.get(at + 1..at + 3)).flatten();
        if let Some(code) = code.and_then(|code| u8::from_str_radix(code, 16).ok()) {
            out.push(code);
            at += 3;
        } else {
            out.push(*byte);
            at += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A picture that was exported with its diagram inside.
fn in_png(bytes: &[u8]) -> Option<String> {
    let mut rest = bytes.get(PNG_START.len()..)?;
    // Each part: how long it is, its name, what it has, and a sum of it.
    while let (Some(long), Some(name)) = (rest.get(..4), rest.get(4..8)) {
        let long = usize::try_from(u32::from_be_bytes(long.try_into().ok()?)).ok()?;
        let content = rest.get(8..8_usize.checked_add(long)?)?;
        if name == PNG_TEXT && content.starts_with(PNG_KEY) {
            let text = std::str::from_utf8(content.get(PNG_KEY.len()..)?).ok()?;
            return Some(decoded(text)).filter(|text| is_its(text));
        }
        rest = rest.get(long.checked_add(12)?..)?;
    }
    None
}
