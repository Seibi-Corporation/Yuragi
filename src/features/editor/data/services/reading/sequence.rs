use egui::{Rect, pos2, vec2};

use super::super::super::models::{
    Connector, ConnectorLook, Diagram, Flow, ObjectId, Pin, ShapeKind, Side,
};
use super::super::Sections;
use crate::core::theme::{YuragiCanvas, YuragiSwatch};

/// Who talks to whom, one thing after another.
#[derive(Debug, Clone, Default)]
pub(super) struct Sequence {
    pub people: Vec<Person>,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone)]
pub(super) struct Person {
    pub name: String,
    pub words: String,
    pub is_actor: bool,
}

#[derive(Debug, Clone)]
pub(super) enum Step {
    Message {
        from: usize,
        to: usize,
        look: ConnectorLook,
    },
    /// Beside a person, or over several.
    Note {
        over: Vec<usize>,
        side: Option<Side>,
        words: String,
    },
    /// A part that repeats, or that happens only sometimes.
    Open(String),
    /// The other way of that part.
    Else(String),
    Close,
}

/// A part that is open while it goes down.
struct Part {
    title: String,
    top: f32,
    /// Its other ways, and where each one starts.
    others: Vec<(f32, String)>,
    /// The columns that it has inside.
    columns: Option<(usize, usize)>,
}

impl Sequence {
    pub fn person(&mut self, name: &str) -> usize {
        let name = name.trim();
        if let Some(index) = self.people.iter().position(|one| one.name == name) {
            return index;
        }
        let (name, words) = (name.to_owned(), name.to_owned());
        self.people.push(Person { name, words, is_actor: false });
        self.people.len() - 1
    }

    /// The middle of each person, with room between them for what they say.
    fn columns(&self) -> Vec<f32> {
        let count = self.people.len();
        let half = |index: usize| self.wide(index) / 2.0;
        let gap = YuragiCanvas::ARRANGE_BESIDE;
        let mut places = vec![0.0_f32; count];
        for one in 1..count {
            let mut place = places[one - 1] + half(one - 1) + half(one) + gap;
            for step in &self.steps {
                let Step::Message { from, to, look } = step else { continue };
                let (first, last) = (*from.min(to), *from.max(to));
                if last == one && first < last {
                    place = place.max(places[first] + Sections::width(&look.words) + gap);
                }
            }
            places[one] = place;
        }
        places
    }

    fn wide(&self, index: usize) -> f32 {
        Sections::width(&self.people[index].words).max(YuragiCanvas::PERSON[0])
    }

    pub fn build(&self) -> Diagram {
        let columns = self.columns();
        let row = YuragiCanvas::MESSAGE;
        let top = YuragiCanvas::ACTOR[1] + YuragiCanvas::STUB;
        let mut diagram = Diagram::default();
        let mut messages: Vec<(usize, usize, f32, &ConnectorLook)> = Vec::new();
        let mut notes: Vec<(Rect, &str)> = Vec::new();
        let mut boxes: Vec<(Rect, String)> = Vec::new();
        let mut others: Vec<(Rect, String)> = Vec::new();
        let mut parts: Vec<Part> = Vec::new();
        let mut y = top + row / 2.0;
        let include = |parts: &mut Vec<Part>, one: usize| {
            for part in parts {
                let (first, last) = part.columns.unwrap_or((one, one));
                part.columns = Some((first.min(one), last.max(one)));
            }
        };
        for step in &self.steps {
            match step {
                Step::Message { from, to, look } => {
                    include(&mut parts, *from);
                    include(&mut parts, *to);
                    messages.push((*from, *to, y, look));
                    y += if from == to { row + row / 2.0 } else { row };
                }
                Step::Note { over, side, words } => {
                    let Some((first, last)) = over.iter().min().zip(over.iter().max()) else {
                        continue;
                    };
                    include(&mut parts, *first);
                    include(&mut parts, *last);
                    let size = vec2(
                        Sections::width(words).max(columns[*last] - columns[*first] + row),
                        Sections::height(words) + YuragiCanvas::SECTION,
                    );
                    let middle = f32::midpoint(columns[*first], columns[*last]);
                    let away = size.x / 2.0 + YuragiCanvas::STUB / 2.0;
                    let middle = match side {
                        Some(Side::Left) => middle - away,
                        Some(_) => middle + away,
                        None => middle,
                    };
                    let top = y - row / 2.0 + YuragiCanvas::SECTION;
                    let corner = pos2(middle - size.x / 2.0, top);
                    notes.push((Rect::from_min_size(corner, size), words));
                    y += size.y + YuragiCanvas::SECTION * 2.0;
                }
                Step::Open(title) => {
                    let (title, top) = (title.clone(), y - row / 2.0);
                    parts.push(Part { title, top, others: Vec::new(), columns: None });
                    y += row;
                }
                Step::Else(title) => {
                    if let Some(part) = parts.last_mut() {
                        part.others.push((y, title.clone()));
                    }
                    y += row;
                }
                Step::Close => {
                    let Some(part) = parts.pop() else { continue };
                    let Some((first, last)) = part.columns else { continue };
                    // The outer ones are a little wider.
                    let away = YuragiCanvas::PERSON[0] / 2.0
                        + YuragiCanvas::SECTION
                        + parts.len() as f32 * -YuragiCanvas::SECTION;
                    let min = pos2(columns[first] - away, part.top);
                    let max = pos2(columns[last] + away, y - row / 2.0 + YuragiCanvas::SECTION);
                    for (y, words) in part.others {
                        let size = vec2(Sections::width(&words), YuragiCanvas::STUB);
                        others.push((Rect::from_min_size(pos2(min.x, y - size.y), size), words));
                    }
                    boxes.push((Rect::from_min_max(min, max), part.title));
                    y += row / 2.0;
                }
            }
        }
        let bottom = y + row / 2.0;
        let lines: Vec<_> = (0..self.people.len())
            .map(|index| self.line(&mut diagram, index, columns[index], [top, bottom]))
            .collect();
        // The outer ones were closed last, and go behind. Their words are over
        // the lines.
        for (frame, title) in boxes.into_iter().rev() {
            write(&mut diagram, ShapeKind::Package, frame, title);
        }
        for (frame, words) in notes {
            let id = write(&mut diagram, ShapeKind::Note, frame, words.to_owned());
            if let Some(shape) = diagram.shape_mut(id) {
                shape.swatch = YuragiSwatch::Amber;
            }
        }
        for (frame, words) in others {
            write(&mut diagram, ShapeKind::Rectangle, frame, words);
        }
        for (from, to, y, look) in messages {
            message(&mut diagram, (lines[from], columns[from]), (lines[to], columns[to]), y, look);
        }
        diagram
    }

    /// The box of a person and the line that goes down from it.
    fn line(
        &self,
        diagram: &mut Diagram,
        index: usize,
        x: f32,
        [top, bottom]: [f32; 2],
    ) -> ObjectId {
        let person = &self.people[index];
        let group = u32::try_from(index).ok().map(|group| group + 1);
        let (kind, size) = if person.is_actor {
            // Its name goes below.
            let [wide, high] = YuragiCanvas::ACTOR;
            (ShapeKind::Actor, vec2(wide, high - YuragiCanvas::STUB / 2.0))
        } else {
            (ShapeKind::Rounded, vec2(self.wide(index), YuragiCanvas::PERSON[1]))
        };
        let foot = if person.is_actor { top - YuragiCanvas::STUB } else { top };
        let frame = Rect::from_min_size(pos2(x - size.x / 2.0, foot - size.y), size);
        let head = write(diagram, kind, frame, person.words.clone());
        let wide = YuragiCanvas::LIFELINE[0];
        let frame = Rect::from_x_y_ranges((x - wide / 2.0)..=(x + wide / 2.0), top..=bottom);
        let line = diagram.add(ShapeKind::Lifeline, frame, YuragiSwatch::default());
        for id in [head, line] {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.group = group;
                if id == head {
                    shape.swatch = YuragiSwatch::Blue;
                }
            }
        }
        line
    }
}

fn write(diagram: &mut Diagram, kind: ShapeKind, frame: Rect, words: String) -> ObjectId {
    let id = diagram.add(kind, frame, YuragiSwatch::default());
    if let Some(shape) = diagram.shape_mut(id) {
        shape.text = words;
    }
    id
}

/// A message goes from the edge of a line to the edge of the other one.
fn message(
    diagram: &mut Diagram,
    from: (ObjectId, f32),
    to: (ObjectId, f32),
    y: f32,
    look: &ConnectorLook,
) {
    let is_own = from.0 == to.0;
    let is_right = is_own || to.1 > from.1;
    let mut pin = |line: ObjectId, y: f32, is_right: bool, flow: Flow| {
        let shape = diagram.shape_mut(line)?;
        let id = u32::try_from(shape.pins.len()).ok()? + 1;
        let side = if is_right { Side::Right } else { Side::Left };
        let along = (y - shape.frame.top()) / shape.frame.height();
        shape.pins.push(Pin { id, name: String::new(), flow, side, along: along.clamp(0.0, 1.0) });
        Some(id)
    };
    let from_pin = pin(from.0, y, is_right, Flow::Out);
    let below = if is_own { y + YuragiCanvas::MESSAGE / 2.0 } else { y };
    let to_pin = pin(to.0, below, is_right == is_own, Flow::In);
    let id = ObjectId::default();
    let look = look.clone();
    diagram.join(Connector { id, from: from.0, to: to.0, from_pin, to_pin, look });
}
