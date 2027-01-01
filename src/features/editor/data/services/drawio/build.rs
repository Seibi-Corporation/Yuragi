use std::collections::{HashMap, HashSet};

use egui::{Rect, Vec2, vec2};

use super::super::super::models::{
    Connector, ConnectorLook, Contour, Diagram, Knot, ObjectId, Paint, ShapeKind,
};
use super::super::{DrawingMaker, PictureReader, Sections};
use super::cells::Cell;
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

/// More than what anybody draws in a page.
const MOST: usize = 20_000;
/// The name of its page that has every layer.
const ROOT: &str = "0";

/// A page with everything that is understood. What is not known is a box with
/// its words, and nothing is lost.
pub(super) fn build(cells: &[Cell]) -> Diagram {
    let mut page = Page::default();
    for cell in cells.iter().take(MOST) {
        page.inside.entry(&cell.parent).or_default().push(cell);
    }
    let layers: Vec<_> = page.inside.get(ROOT).into_iter().flatten().copied().collect();
    let known: HashSet<_> = cells.iter().map(|cell| cell.id.as_str()).collect();
    // One whose parent is not there is still drawn.
    let loose = cells.iter().filter(|cell| {
        cell.parent != ROOT && cell.id != ROOT && !known.contains(cell.parent.as_str())
    });
    for cell in layers.into_iter().chain(loose) {
        page.add(cell);
    }
    for cell in cells.iter().filter(|cell| cell.is_edge).take(MOST) {
        page.join(cell);
    }
    page.diagram
}

#[derive(Default)]
struct Page<'a> {
    diagram: Diagram,
    inside: HashMap<&'a str, Vec<&'a Cell>>,
    /// The object that each cell is. The rows of a table are all the table.
    objects: HashMap<&'a str, ObjectId>,
}

impl<'a> Page<'a> {
    /// A cell, and everything inside it, from the back to the front. A wrong
    /// file can say that something is inside itself.
    fn whole(&self, root: &'a Cell) -> Vec<&'a Cell> {
        let (mut all, mut waiting) = (Vec::new(), vec![root]);
        let mut seen: HashSet<*const Cell> = HashSet::new();
        while let Some(cell) = waiting.pop() {
            if seen.insert(std::ptr::from_ref(cell)) {
                all.push(cell);
                let inside = self.inside.get(cell.id.as_str());
                // The last one that goes in is the first one that comes out.
                waiting.extend(inside.into_iter().flatten().rev());
            }
        }
        all
    }

    fn add(&mut self, root: &'a Cell) {
        let whole = self.whole(root);
        for cell in whole.iter().filter(|cell| cell.is_vertex && !cell.is_on_line) {
            if self.objects.contains_key(cell.id.as_str()) {
                continue;
            }
            let inside = self.inside.get(cell.id.as_str()).cloned().unwrap_or_default();
            if let Some(table) = self.table(cell, &inside) {
                // Everything inside it is the same object.
                for cell in self.whole(cell) {
                    self.objects.insert(&cell.id, table);
                }
            } else if !cell.style.is_group() {
                self.shape(cell, !inside.is_empty());
            }
        }
        for group in whole.iter().filter(|cell| cell.style.is_group()) {
            let ids = self.whole(group).into_iter();
            let mut ids: Vec<_> =
                ids.filter_map(|cell| self.objects.get(cell.id.as_str()).copied()).collect();
            ids.dedup();
            // What was together stays together.
            if ids.len() > 1 {
                self.diagram.group(&ids);
            }
        }
    }

    fn shape(&mut self, cell: &'a Cell, has_things: bool) {
        let Some(frame) = cell.frame else { return };
        let is_box = has_things && cell.style.is_container();
        let kind = match cell.style.kind() {
            _ if is_box && cell.style.is_lane() => ShapeKind::Lane,
            _ if is_box => ShapeKind::Package,
            kind => kind,
        };
        let size = frame.size().max(Vec2::splat(YuragiCanvas::DRAWING_LEAST));
        // A word is never cut in two because our letters are a little wider.
        let words = cell.words.split_whitespace().map(|word| word.chars().count()).max();
        let word = f32::from(u16::try_from(words.unwrap_or_default()).unwrap_or(u16::MAX));
        let word = word * YuragiCanvas::LETTER_WIDE + 2.0 * YuragiCanvas::TEXT_MARGIN;
        let size = if kind == ShapeKind::Text {
            size
        } else {
            size.max(vec2(word / kind.text_width(), 0.0))
        };
        let frame = Rect::from_center_size(frame.center(), size);
        let id = self.diagram.add(kind, frame, cell.style.swatch());
        self.objects.insert(&cell.id, id);
        let photo = cell.style.get("image").and_then(photo);
        let Some(shape) = self.diagram.shape_mut(id) else { return };
        shape.text.clone_from(&cell.words);
        if let Some(photo) = photo {
            (shape.kind, shape.picture) = (ShapeKind::Picture, Some(photo));
        }
        if kind == ShapeKind::Text && shape.text.is_empty() {
            self.diagram.remove(&[id]);
            self.objects.remove(cell.id.as_str());
        }
    }

    /// A box with rows of words is one figure, with its parts.
    fn table(&mut self, cell: &Cell, inside: &[&'a Cell]) -> Option<ObjectId> {
        let is_rows = cell.style.is_container()
            && !inside.is_empty()
            // Of lanes, each one is a figure.
            && !inside.iter().any(|one| one.style.is_container())
            && cell.style.get("childLayout").is_some_and(|way| way.ends_with("Layout"));
        let frame = cell.frame.filter(|_| is_rows)?;
        let is_table = cell.style.get("shape") == Some("table");
        let mut text = cell.words.clone();
        let mut has_line = false;
        for row in inside {
            let is_line = row.style.get("line").is_some();
            let words = self.words_in(row);
            if (is_line && has_line) || !has_line {
                text.push_str("\n--");
                has_line = true;
            }
            if !is_line && !words.is_empty() {
                text.push('\n');
                text.push_str(&words);
            }
        }
        let kind = if is_table { ShapeKind::Table } else { ShapeKind::Class };
        let size = vec2(Sections::width(&text), Sections::height(&text)).max(frame.size());
        let frame = Rect::from_min_size(frame.min, size);
        let id = self.diagram.add(kind, frame, cell.style.swatch());
        self.diagram.shape_mut(id)?.text = text;
        Some(id)
    }

    /// The words of a row, with the ones of its cells.
    fn words_in(&self, row: &'a Cell) -> String {
        let words = self.whole(row).into_iter().map(|cell| cell.words.replace('\n', " "));
        words.filter(|words| !words.is_empty()).collect::<Vec<_>>().join(" ")
    }

    fn join(&mut self, cell: &Cell) {
        let end = |end: &Option<String>| self.objects.get(end.as_deref()?).copied();
        let (from, to) = (end(&cell.source), end(&cell.target));
        let Some((from, to)) = from.zip(to) else {
            self.line(cell, from, to);
            return;
        };
        let style = &cell.style;
        let mut look = ConnectorLook {
            start: style.tip("startArrow", false),
            end: Some(style.tip("endArrow", true)),
            line: style.line(),
            way: style.way(),
            words: cell.words.clone(),
            ..ConnectorLook::default()
        };
        // Other words can be on it, near one of its ends.
        for label in self.inside.get(cell.id.as_str()).into_iter().flatten() {
            let place = match label.along {
                along if along < -0.5 => &mut look.start_words,
                along if along > 0.5 => &mut look.end_words,
                _ => &mut look.words,
            };
            if place.is_empty() {
                place.clone_from(&label.words);
            }
        }
        let id = ObjectId::default();
        self.diagram.join(Connector { id, from, to, from_pin: None, to_pin: None, look });
    }

    /// A line with an end that is in no figure is a drawing.
    fn line(&mut self, cell: &Cell, from: Option<ObjectId>, to: Option<ObjectId>) {
        let middle = |id: Option<ObjectId>| Some(self.diagram.shape(id?)?.frame.center());
        let points = middle(from).into_iter().chain(cell.way.iter().copied()).chain(middle(to));
        let knots: Vec<_> = points.map(Knot::corner).collect();
        if knots.len() < 2 {
            return;
        }
        let contour = Contour { knots, is_closed: false };
        let paint = Paint { fill: None, line: Paint::INK.fill, width: 2.0, ..Paint::INK };
        let Some((drawing, frame)) = DrawingMaker::fit(&[contour], Some(paint)) else { return };
        let id = self.diagram.add(ShapeKind::Drawing, frame, YuragiSwatch::default());
        if let Some(shape) = self.diagram.shape_mut(id) {
            shape.drawing = Some(drawing);
        }
    }
}

/// A photo that is inside the file. The ones of a page of the internet are not
/// looked for.
fn photo(address: &str) -> Option<super::super::super::models::Picture> {
    use base64::Engine as _;
    let inside = address.strip_prefix("data:image/")?;
    let (_, letters) = inside.split_once(',')?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(letters).ok()?;
    PictureReader::read(bytes).ok()
}
