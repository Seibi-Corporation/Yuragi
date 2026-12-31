//! Machines made with the blocks with energy.

use egui::Rect;

use super::super::super::models::{Cube, CubeKind, Diagram, Shape, ShapeKind, Way};
use super::super::corner_of;
use crate::core::theme::YuragiSwatch;

/// Two walls that sticky pistons keep closed. The lever turns off the torch,
/// and they open.
pub fn door() -> Diagram {
    draw(&[
        "d p> s . . s p< d",
        "d p> s . . s p< d",
        "d p> s . . s p< d",
        "d . . . . . . d",
        "d d d d d d d d",
        ". . . t^ . . . .",
        ". . . s l . . .",
    ])
}

/// A torch that turns itself off, late: the light goes around.
pub fn clock() -> Diagram {
    draw(&[". . o . o .", "s t> d r> d o", "r^ . . . d o", "d d r< r< d o", "o o . . o ."])
}

/// A pulse that goes from note to note.
pub fn music() -> Diagram {
    const NOTES: [u8; 8] = [7, 14, 11, 19, 16, 23, 14, 19];
    let mut rows = [String::from(". "), String::from("b "), String::from(". ")];
    for index in 0..NOTES.len() {
        let is_last = index + 1 == NOTES.len();
        rows[0].push_str("o . ");
        rows[1].push_str(if is_last { "d . " } else { "d r> " });
        rows[2].push_str("n . ");
    }
    let mut diagram = draw(&rows.each_ref().map(String::as_str));
    let notes = diagram.shapes().iter();
    let notes = notes.filter(|shape| shape.cube.is_some_and(|cube| cube.kind == CubeKind::Note));
    let notes: Vec<_> = notes.map(|shape| shape.id).collect();
    for (id, note) in notes.into_iter().zip(NOTES) {
        if let Some(cube) = diagram.shape_mut(id).and_then(|shape| shape.cube.as_mut()) {
            cube.note = note;
        }
    }
    diagram
}

/// One bomb lights the next, and the wall falls.
pub fn blast() -> Diagram {
    draw(&[". . . w w w w w", ". . . w g w g w", "l d d x w x w x", "k k k k k k k k"])
}

/// A cell in each word: what it is, and where its front looks. A dot is an
/// empty cell.
fn draw(rows: &[&str]) -> Diagram {
    let mut diagram = Diagram::default();
    for (y, row) in (0..).zip(rows) {
        for (x, word) in (0..).zip(row.split_whitespace()) {
            let mut letters = word.chars();
            let Some(kind) = letters.next().and_then(kind_of) else { continue };
            let mut cube = Cube::new(kind);
            cube.way = match letters.next() {
                Some('<') => Way::Left,
                Some('^') => Way::Up,
                _ => Way::Right,
            };
            if kind == CubeKind::Repeater {
                cube.delay = 3;
            }
            let frame = Rect::from_min_size(corner_of([x, y]), Cube::size());
            let id = diagram.add(ShapeKind::Cube, frame, YuragiSwatch::default());
            if let Some(shape) = diagram.shape_mut(id) {
                shape.cube = Some(cube);
                shape.level = if cube.is_lit() { Shape::FULL } else { 0.0 };
            }
        }
    }
    diagram
}

const fn kind_of(letter: char) -> Option<CubeKind> {
    Some(match letter {
        's' => CubeKind::Stone,
        'w' => CubeKind::Planks,
        'g' => CubeKind::Glass,
        'k' => CubeKind::Obsidian,
        'l' => CubeKind::Lever,
        'b' => CubeKind::StoneButton,
        't' => CubeKind::Torch,
        'd' => CubeKind::Dust,
        'r' => CubeKind::Repeater,
        'o' => CubeKind::Lamp,
        'p' => CubeKind::StickyPiston,
        'n' => CubeKind::Note,
        'x' => CubeKind::Bomb,
        _ => return None,
    })
}
