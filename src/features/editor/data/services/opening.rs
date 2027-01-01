//! Opens the drawing of a technology: each of its parts is a figure with its own
//! color and its own points.

use egui::Rect;

use super::super::models::{Diagram, ObjectId, Paint, Shape, ShapeKind};
use super::TechPlaces;
use crate::core::theme::YuragiSwatch;

/// Changes a technology for its parts and its name, as they are in each state.
/// `parts` draws it with a color. Returns all of them.
pub fn open_drawing(
    diagram: &mut Diagram,
    id: ObjectId,
    parts: impl Fn(YuragiSwatch) -> Diagram,
) -> Vec<ObjectId> {
    let Some(was) = diagram.shape(id).cloned() else { return Vec::new() };
    let Some(tech) = was.tech.clone() else { return Vec::new() };
    let first = parts(was.swatch);
    let area = |shape: &Shape| shape.frame.area();
    let all = first.shapes().iter().enumerate();
    let largest = all.max_by(|one, other| area(one.1).total_cmp(&area(other.1)));
    let Some((largest, _)) = largest else { return Vec::new() };
    // The largest one is still the same object, with its lines and its blocks.
    let ids: Vec<_> = (0..first.shapes().len())
        .map(|index| if index == largest { id } else { diagram.copy_of(&bare(&was)) })
        .collect();
    let name = diagram.copy_of(&bare(&was));
    let others: Vec<_> = ids.iter().copied().filter(|one| *one != id).chain([name]).collect();
    diagram.group_with(id, &others);
    let whole: Vec<_> = ids.iter().copied().chain([name]).collect();
    let states = diagram.states(&[id]);
    for state in &states {
        diagram.show_state(&whole, state.id);
        let Some(now) = diagram.shape(id).cloned() else { continue };
        let places = TechPlaces::of(&tech, now.frame);
        let drawn = parts(now.swatch);
        let Some(bounds) = drawn.bounds() else { continue };
        let place = TechPlaces::fit(places.drawing, bounds.size());
        let scale = place.width() / bounds.width();
        for (part, one) in drawn.shapes().iter().zip(&ids) {
            let Some(shape) = diagram.shape_mut(*one) else { continue };
            let corner = place.min + (part.frame.min - bounds.min) * scale;
            shape.frame = Rect::from_min_size(corner, part.frame.size() * scale);
            shape.kind = ShapeKind::Drawing;
            shape.swatch = now.swatch;
            shape.set_away(now.is_away());
            // Its lines grow with it.
            let wider = |paint: Paint| Paint { width: paint.width * scale, ..paint };
            let drawing = part.drawing.as_ref();
            shape.drawing = drawing.map(|drawing| drawing.painted(drawing.paint().map(wider)));
        }
        if let Some(shape) = diagram.shape_mut(name) {
            shape.frame = places.name;
            shape.kind = ShapeKind::Text;
            shape.text.clone_from(&tech.name);
            shape.set_away(now.is_away());
        }
    }
    diagram.show_state(&whole, was.looks.now());
    if let Some(shape) = diagram.shape_mut(id) {
        shape.tech = None;
    }
    // From the back to the front, as they were drawn.
    for one in &whole {
        diagram.bring_to_front(&[*one]);
    }
    whole
}

/// One more in the same place and in the same states, without what it was.
fn bare(was: &Shape) -> Shape {
    Shape { tech: None, entrance: None, name: String::new(), is_asked: false, ..was.clone() }
}
