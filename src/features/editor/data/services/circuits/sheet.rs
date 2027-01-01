use std::collections::BTreeMap;

use egui::{Rect, Vec2, pos2, vec2};

use super::super::super::models::{
    Chip, ChipKind, Connector, ConnectorLook, Diagram, Flow, ObjectId, PinId, ShapeKind, Side,
};
use super::super::Snapping;
use super::{Use, parts};
use crate::core::theme::{YuragiCanvas, YuragiSpacing, YuragiSwatch};

/// A part, and the pin where a line arrives.
type Joint = (ObjectId, Option<u32>);

/// Reads the sheet of a circuit. `a: nand inputs=3 @1` is a part in the second
/// column, and `a.o0 > b.1, c` a line from it to two others. In the place of a
/// part, `#clock` is a name: it goes to all the ones that say it, without a line
/// across everything.
pub struct Sheet<'a> {
    diagram: Diagram,
    names: BTreeMap<&'a str, ObjectId>,
    /// The parts of each column, from the top. The first number is its row: a
    /// long circuit goes on below, after a line with `---`.
    columns: BTreeMap<(usize, usize), Vec<ObjectId>>,
    row: usize,
}

impl<'a> Sheet<'a> {
    pub fn read(text: &'a str, place: Use) -> Option<Diagram> {
        let (diagram, names, columns) = (Diagram::default(), BTreeMap::new(), BTreeMap::new());
        let mut sheet = Self { diagram, names, columns, row: 0 };
        let lines: Vec<_> = text.lines().filter(|line| !line.trim().is_empty()).collect();
        for line in lines.iter().filter(|line| !line.contains('>')) {
            if line.starts_with("---") {
                sheet.row += 1;
                continue;
            }
            sheet.part(line, place)?;
        }
        let has_names = text.contains('#');
        sheet.put_in_columns(has_names);
        for line in lines.iter().filter(|line| line.contains('>')) {
            sheet.wire(line)?;
        }
        Some(sheet.diagram)
    }

    fn part(&mut self, line: &'a str, place: Use) -> Option<()> {
        let (name, rest) = line.split_once(':')?;
        let (what, column) = rest.rsplit_once('@')?;
        let words: Vec<_> = what.split_whitespace().collect();
        let id = parts::add(&mut self.diagram, name, &words, place)?;
        self.names.insert(name, id);
        let column = (self.row, column.trim().parse().ok()?);
        self.columns.entry(column).or_default().push(id);
        Some(())
    }

    /// Side by side, each column in the middle of the tallest one.
    fn put_in_columns(&mut self, has_names: bool) {
        let across =
            if has_names { YuragiCanvas::CIRCUIT_NAMES } else { YuragiCanvas::CIRCUIT_ACROSS };
        let gap = vec2(across, YuragiCanvas::CIRCUIT_DOWN);
        let mut middle = 0.0;
        for row in 0..=self.row {
            let columns = self.columns.range((row, 0)..(row + 1, 0));
            let sizes: Vec<Vec<Vec2>> = columns
                .clone()
                .map(|(_, ids)| {
                    let shapes = ids.iter().filter_map(|id| self.diagram.shape(*id));
                    shapes.map(|shape| shape.frame.size()).collect()
                })
                .collect();
            let tall = |sizes: &[Vec2]| sizes.iter().map(|size| size.y + gap.y).sum::<f32>();
            let most = sizes.iter().map(|sizes| tall(sizes)).fold(0.0, f32::max);
            if row > 0 {
                middle += most / 2.0 + YuragiCanvas::BESIDE;
            }
            let mut left = 0.0;
            for ((_, ids), sizes) in columns.zip(&sizes) {
                let wide = sizes.iter().map(|size| size.x).fold(0.0, f32::max);
                let mut top = Snapping::on_grid(middle - (tall(sizes) - gap.y) / 2.0);
                for (id, size) in ids.iter().zip(sizes) {
                    let corner = pos2(Snapping::on_grid(left + (wide - size.x) / 2.0), top);
                    if let Some(shape) = self.diagram.shape_mut(*id) {
                        shape.frame = Rect::from_min_size(corner, *size);
                    }
                    top = Snapping::on_grid(top + size.y + gap.y);
                }
                left += wide + gap.x;
            }
            middle += most / 2.0;
        }
    }

    fn wire(&mut self, line: &str) -> Option<()> {
        let (from, all) = line.split_once('>')?;
        for to in all.split(',').map(str::trim) {
            let ends = match (from.trim().strip_prefix('#'), to.strip_prefix('#')) {
                (None, None) => (self.end(from, Flow::Out)?, self.end(to, Flow::In)?),
                (Some(name), None) => {
                    let to = self.end(to, Flow::In)?;
                    (self.tunnel(name, to, true)?, to)
                }
                (None, Some(name)) => {
                    let from = self.end(from, Flow::Out)?;
                    (from, self.tunnel(name, from, false)?)
                }
                _ => return None,
            };
            let ((from, from_pin), (to, to_pin)) = ends;
            let (id, look) = (ObjectId::default(), ConnectorLook::default());
            self.diagram.join(Connector { id, from, to, from_pin, to_pin, look })?;
        }
        Some(())
    }

    /// A name beside a pin: where its line goes, or where it comes from.
    fn tunnel(&mut self, name: &str, (id, pin): Joint, comes: bool) -> Option<Joint> {
        let shape = self.diagram.shape(id)?;
        let (at, side) = shape.pin(pin).map_or_else(
            || (if comes { shape.frame.left_center() } else { shape.frame.right_center() }, None),
            |pin| (pin.place(shape.frame), Some(pin.side)),
        );
        let (size, away) = (Vec2::from(YuragiCanvas::CIRCUIT_NAME), YuragiCanvas::CIRCUIT_LEAD);
        let down =
            if side == Some(Side::Bottom) { size.y / 2.0 + YuragiSpacing::GAP_4 } else { 0.0 };
        let left = if comes { at.x - away - size.x } else { at.x + away };
        let frame = Rect::from_min_size(pos2(left, at.y - size.y / 2.0 + down), size);
        let chip = Chip { is_reversed: comes, ..Chip::new(ChipKind::Tunnel) };
        // Beside a name that is there already, and not over it.
        let mut frame = frame;
        let aside = if comes { -size.x - away / 2.0 } else { size.x + away / 2.0 };
        while self.diagram.shapes().iter().any(|one| one.id != id && one.frame.intersects(frame)) {
            frame = frame.translate(vec2(aside, 0.0));
        }
        let bits = self.bits_of(id, pin);
        let new = self.diagram.add(ShapeKind::Chip, frame, YuragiSwatch::default());
        self.diagram.set_chip(new, Chip { bits, ..chip });
        name.clone_into(&mut self.diagram.shape_mut(new)?.text);
        Some((new, Some(PinId::FIRST)))
    }

    /// How many bits go through a pin.
    fn bits_of(&self, id: ObjectId, pin: Option<u32>) -> u8 {
        let chip = self.diagram.shape(id).and_then(|shape| shape.chip);
        let plan = chip.map(|chip| chip.plan()).unwrap_or_default();
        plan.iter().find(|one| Some(one.id) == pin).map_or(1, |one| one.bits)
    }

    /// A part and its pin: by its name, by the number of an input, or `o0` for
    /// the first output. Without one, the first of that side.
    fn end(&self, text: &str, flow: Flow) -> Option<Joint> {
        let text = text.trim();
        let (name, pin) = text.split_once('.').map_or((text, None), |(a, b)| (a, Some(b)));
        let id = *self.names.get(name)?;
        let shape = self.diagram.shape(id)?;
        if shape.pins.is_empty() {
            return pin.is_none().then_some((id, None));
        }
        let found = match pin {
            // A tunnel has only one, for whoever comes or goes.
            None => shape.pins.iter().find(|one| one.flow == flow).or(shape.pins.first())?.id,
            Some("sel") => PinId::CONTROL,
            Some("nq") => PinId::OUT_B,
            Some(pin) => {
                let output = pin.strip_prefix('o').and_then(|rest| rest.parse::<u32>().ok());
                match (pin.parse::<u32>(), output) {
                    (Ok(number), _) => PinId::FIRST + number.checked_sub(1)?,
                    (_, Some(number)) => PinId::OUT + number,
                    _ => shape.pins.iter().find(|one| one.flow == flow && one.name == pin)?.id,
                }
            }
        };
        shape.pin(Some(found))?;
        Some((id, Some(found)))
    }
}
