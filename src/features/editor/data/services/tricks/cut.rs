use egui::epaint::Vertex;
use egui::{Color32, Mesh, Pos2, Vec2};

use super::Cell;

/// The part of a mesh that is inside of a cell. The colors and the photos go on
/// through the cut.
#[must_use]
pub fn cut(mesh: &Mesh, middle: Pos2, cell: &Cell) -> Mesh {
    let mut part = Mesh::with_texture(mesh.texture_id);
    let corners = cell.corners.map(|corner| middle + corner);
    let low = corners.iter().fold(corners[0], |low, one| low.min(*one));
    let high = corners.iter().fold(corners[0], |high, one| high.max(*one));
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let points = [0, 1, 2].map(|index| mesh.vertices[triangle[index] as usize]);
        let is_out = |is: fn(&Pos2) -> f32, low: f32, high: f32| {
            points.iter().all(|one| is(&one.pos) < low)
                || points.iter().all(|one| is(&one.pos) > high)
        };
        if is_out(|one| one.x, low.x, high.x) || is_out(|one| one.y, low.y, high.y) {
            continue;
        }
        let mut polygon = points.to_vec();
        for side in 0..corners.len() {
            let (from, to) = (corners[side], corners[(side + 1) % corners.len()]);
            polygon = keep_inside(&polygon, from, to - from);
            if polygon.len() < 3 {
                break;
            }
        }
        if polygon.len() < 3 {
            continue;
        }
        let first = u32::try_from(part.vertices.len()).unwrap_or(u32::MAX);
        let count = u32::try_from(polygon.len()).unwrap_or(u32::MAX);
        part.vertices.extend(polygon);
        for index in 1..count - 1 {
            part.add_triangle(first, first + index, first + index + 1);
        }
    }
    part
}

/// What is at the right side of a line, as the clock goes around the cell.
fn keep_inside(polygon: &[Vertex], from: Pos2, line: Vec2) -> Vec<Vertex> {
    let side = |one: &Vertex| line.x * (one.pos.y - from.y) - line.y * (one.pos.x - from.x);
    let mut kept = Vec::with_capacity(polygon.len() + 1);
    for (index, one) in polygon.iter().enumerate() {
        let next = &polygon[(index + 1) % polygon.len()];
        let (here, there) = (side(one), side(next));
        if here >= 0.0 {
            kept.push(*one);
        }
        if (here >= 0.0) != (there >= 0.0) {
            kept.push(between(one, next, here / (here - there)));
        }
    }
    kept
}

fn between(one: &Vertex, other: &Vertex, along: f32) -> Vertex {
    let mix = |from: u8, to: u8| egui::lerp(f32::from(from)..=f32::from(to), along).round() as u8;
    let (from, to) = (one.color.to_array(), other.color.to_array());
    let [r, g, b, a] = std::array::from_fn(|index| mix(from[index], to[index]));
    Vertex {
        pos: one.pos.lerp(other.pos, along),
        uv: one.uv.lerp(other.uv, along),
        color: Color32::from_rgba_premultiplied(r, g, b, a),
    }
}
