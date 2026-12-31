use egui::{Color32, Mesh, Painter, Pos2, Shape, Stroke};

/// How many slices make the neck between two bodies.
const SLICES: u8 = 24;

/// The neck of liquid between two circles that are close. Each side is an arc
/// that touches both without a crease, and it breaks when the arcs meet.
#[derive(Debug, Clone, PartialEq)]
pub struct LiquidNeck {
    top: Vec<Pos2>,
    bottom: Vec<Pos2>,
}

impl LiquidNeck {
    /// `join` is the size of the arcs, in radii of the smaller circle: the
    /// larger, the farther they stay joined. `None` when they are apart, or one
    /// is inside the other.
    #[must_use]
    pub fn between(one: (Pos2, f32), other: (Pos2, f32), join: f32) -> Option<Self> {
        let (large, small) = if one.1 >= other.1 { (one, other) } else { (other, one) };
        let ((a, large), (b, small)) = (large, small);
        let distance = a.distance(b);
        // How much the small one shows: the arc grows from nothing as it comes
        // out.
        let shown = (distance - (large - small)) / small.max(f32::EPSILON);
        let arc = join * small * shown.clamp(0.0, 1.0);
        if arc < 1.0 {
            return None;
        }
        // The center of the arc, along the line between both and off it.
        let (from_a, from_b) = (large + arc, small + arc);
        let along = (distance.powi(2) + from_a.powi(2) - from_b.powi(2)) / (2.0 * distance);
        let off = (from_a.powi(2) - along.powi(2)).max(0.0).sqrt();
        if off <= arc {
            return None;
        }
        let first = (-off).atan2(-along);
        let last = (-off).atan2(distance - along);
        let way = (b - a).normalized();
        let side = |sign: f32| -> Vec<Pos2> {
            (0..=SLICES)
                .map(|slice| {
                    let angle = egui::lerp(first..=last, f32::from(slice) / f32::from(SLICES));
                    let half = off + angle.sin() * arc;
                    a + way * (along + angle.cos() * arc) + way.rot90() * half * sign
                })
                .collect()
        };
        Some(Self { top: side(1.0), bottom: side(-1.0) })
    }

    pub fn paint(&self, painter: &Painter, color: Color32, outline: f32) {
        let mut mesh = Mesh::default();
        for (top, bottom) in self.top.iter().zip(&self.bottom) {
            mesh.colored_vertex(*top, color);
            mesh.colored_vertex(*bottom, color);
        }
        for slice in 0..u32::from(SLICES) {
            let first = slice * 2;
            mesh.add_triangle(first, first + 1, first + 2);
            mesh.add_triangle(first + 1, first + 2, first + 3);
        }
        painter.add(mesh);
        // The mesh has hard edges: a line of the same color softens them.
        for edge in [&self.top, &self.bottom] {
            painter.add(Shape::line(edge.clone(), Stroke::new(outline, color)));
        }
    }
}
