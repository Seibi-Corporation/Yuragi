//! A workbook: a zip with a page for each sheet, and the words apart.

use std::io::{Cursor, Read as _};

use usvg::roxmltree::{Document, Node, ParsingOptions};
use zip::ZipArchive;

use super::{MOST_COLUMNS, MOST_ROWS, Table};

/// No sheet of a diagram is this long: it would be made to fill the memory.
const MOST_BYTES: u64 = 64 << 20;
const WORDS: &str = "xl/sharedstrings.xml";
const BOOK: &str = "xl/workbook.xml";
const LINKS: &str = "xl/_rels/workbook.xml.rels";
const FOLDER: &str = "xl/";

type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;

pub(super) fn read(bytes: &[u8], wanted: &str) -> Option<Table> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).ok()?;
    let sheets = sheets(&mut archive)?;
    let chosen = sheets.iter().find(|(name, _)| name == wanted).or_else(|| sheets.first())?;
    let words = shared(&mut archive);
    let page = text(&mut archive, &chosen.1)?;
    let page = parse(&page)?;
    let rows = page.descendants().filter(|node| node.tag_name().name() == "row");
    let rows: Vec<_> = rows.take(MOST_ROWS).map(|row| cells(row, &words)).collect();
    let rows = rows.into_iter().filter(|row| row.iter().any(|cell| !cell.trim().is_empty()));
    let names = sheets.iter().map(|(name, _)| name.clone()).collect();
    Table::of(rows.collect(), names, chosen.0.clone())
}

fn text(archive: &mut Archive<'_>, name: &str) -> Option<String> {
    // Not every program writes the large letters of the names.
    let mut names = archive.file_names().filter_map(Result::ok);
    let own = names.find(|own| own.eq_ignore_ascii_case(name))?.into_owned();
    drop(names);
    let file = archive.by_name(&own).ok()?;
    let mut text = String::new();
    // One more, to know that there was too much.
    file.take(MOST_BYTES + 1).read_to_string(&mut text).ok()?;
    (text.len() as u64 <= MOST_BYTES).then_some(text)
}

fn parse(text: &str) -> Option<Document<'_>> {
    let way = ParsingOptions { allow_dtd: false, ..ParsingOptions::default() };
    Document::parse_with_options(text, way).ok()
}

/// What a part says of itself, whatever its letters are.
fn said<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    let mut all = node.attributes();
    all.find(|one| one.name().eq_ignore_ascii_case(name)).map(|one| one.value())
}

/// The name of each sheet, and its file.
fn sheets(archive: &mut Archive<'_>) -> Option<Vec<(String, String)>> {
    let (book, links) = (text(archive, BOOK)?, text(archive, LINKS)?);
    let (book, links) = (parse(&book)?, parse(&links)?);
    let file = |id: &str| {
        let mut links = links.descendants().filter(|one| said(*one, "id") == Some(id));
        let target = said(links.next()?, "target")?;
        // From the root of the zip, or from the folder of the book.
        Some(match target.strip_prefix('/') {
            Some(whole) => whole.to_owned(),
            None => [FOLDER, target].concat(),
        })
    };
    let sheets = book.descendants().filter(|node| node.tag_name().name() == "sheet");
    let sheets = sheets.filter_map(|sheet| {
        let id = sheet.attributes().find(|one| one.name() == "id" && one.namespace().is_some())?;
        Some((sheet.attribute("name")?.to_owned(), file(id.value())?))
    });
    Some(sheets.collect()).filter(|sheets: &Vec<_>| !sheets.is_empty())
}

/// The words that the cells only point at.
fn shared(archive: &mut Archive<'_>) -> Vec<String> {
    let Some(text) = text(archive, WORDS) else { return Vec::new() };
    let Some(page) = parse(&text) else { return Vec::new() };
    let all = page.root_element().children().filter(|node| node.tag_name().name() == "si");
    all.map(written).collect()
}

/// All the words of a part, without how they are read aloud.
fn written(node: Node<'_, '_>) -> String {
    let words = node.descendants().filter(|one| {
        let is_sound =
            one.ancestors().any(|above| above.tag_name().name().eq_ignore_ascii_case("rph"));
        one.tag_name().name() == "t" && !is_sound
    });
    words.filter_map(|one| one.text()).collect()
}

fn cells(row: Node<'_, '_>, words: &[String]) -> Vec<String> {
    let mut cells = Vec::new();
    for cell in row.children().filter(|node| node.tag_name().name() == "c") {
        // The empty ones are not there, so each one says its place.
        let place = cell.attribute("r").and_then(column).unwrap_or(cells.len());
        if place >= MOST_COLUMNS {
            break;
        }
        if cells.len() <= place {
            cells.resize(place + 1, String::new());
        }
        let value = || {
            let value = cell.children().find(|one| one.tag_name().name() == "v");
            value.and_then(|one| one.text()).unwrap_or_default()
        };
        cells[place] = match cell.attribute("t") {
            Some("s") => {
                let index = value().trim().parse::<usize>().ok();
                index.and_then(|index| words.get(index)).cloned().unwrap_or_default()
            }
            Some(kind) if kind.eq_ignore_ascii_case("inlinestr") => written(cell),
            _ => value().to_owned(),
        };
    }
    cells
}

/// The letters of a place, as `AB12`, in a number from 0.
fn column(place: &str) -> Option<usize> {
    let mut letters = place.chars().take_while(char::is_ascii_alphabetic);
    let number = letters.try_fold(0_usize, |number, letter| {
        let digit = letter.to_ascii_uppercase() as usize - 'A' as usize + 1;
        number.checked_mul(26)?.checked_add(digit)
    })?;
    number.checked_sub(1)
}
