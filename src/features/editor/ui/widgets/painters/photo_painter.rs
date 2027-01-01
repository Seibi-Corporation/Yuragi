use egui::{Color32, Id, Mesh, Painter, Pos2, Rect, Vec2, pos2};

use super::super::super::super::data::models::{Shape, Skin};
use super::super::super::super::data::services::Outline;
use super::photo_cache::PhotoCache;
use crate::core::theme::{YuragiCanvas, YuragiColors};
use crate::core::widgets::YuragiFade;

/// Paints the photo of a shape inside of its figure. It is cut and never
/// stretched, whatever the frame.
pub struct PhotoPainter;

impl PhotoPainter {
    /// Where the shape rests. Does nothing when it has no photo.
    pub fn paint(painter: &Painter, shape: &Shape, frame: Rect, zoom: f32) {
        if shape.picture.is_some() {
            let outline = Outline::fine(shape.kind, frame, zoom);
            Self::paint_in(painter, shape, frame, &outline, &outline, 1.0);
        }
    }

    /// `rest` is the outline in `frame`, and `now` the same one out of shape.
    pub fn paint_in(
        painter: &Painter,
        shape: &Shape,
        frame: Rect,
        rest: &Outline,
        now: &Outline,
        opacity: f32,
    ) {
        let Some(picture) = &shape.picture else { return };
        // Repeated, it is a texture.
        if shape.texture.is_some_and(|texture| texture.skin == Skin::Photo) {
            return;
        }
        let texture = PhotoCache::texture(painter.ctx(), picture);
        let id = Id::unique(("yuragi_photo", picture.key()));
        let there = YuragiFade::open(painter.ctx(), id, texture.is_some());
        if there < 1.0 {
            let wait = YuragiColors::of(painter.ctx()).divider;
            let color = wait.gamma_multiply(opacity * (1.0 - there));
            painter.add(fan(now.points(), Mesh::default(), |_| (Pos2::ZERO, color)));
        }
        let Some(texture) = texture else { return };
        // The part of the photo that is seen, from its middle.
        let wide = frame.width() / frame.height() / picture.proportion();
        let part = Vec2::new(wide.min(1.0), 1.0 / wide.max(1.0));
        let color = YuragiCanvas::PICTURE_TINT.gamma_multiply(opacity * there);
        let middle = pos2(0.5, 0.5);
        let mesh = fan(now.points(), Mesh::with_texture(texture.id()), |index| {
            let place = index.and_then(|index| rest.points().get(index));
            let away = place.map_or(Vec2::ZERO, |place| *place - frame.center());
            (middle + away / frame.size() * part, color)
        });
        painter.add(mesh);
    }
}

/// Fills from the middle, because half way between two figures an outline can
/// have corners that go in. `vertex` gives the place in the texture and the
/// color of each point, or of the middle with `None`.
pub fn fan(
    points: &[Pos2],
    mut mesh: Mesh,
    vertex: impl Fn(Option<usize>) -> (Pos2, Color32),
) -> Mesh {
    let Some(first) = points.first() else { return mesh };
    let bounds = points.iter().fold(Rect::from_pos(*first), |mut bounds, point| {
        bounds.extend_with(*point);
        bounds
    });
    let mut put = |pos, index| {
        let (uv, color) = vertex(index);
        mesh.vertices.push(egui::epaint::Vertex { pos, uv, color });
    };
    put(bounds.center(), None);
    for (index, point) in points.iter().enumerate() {
        put(*point, Some(index));
    }
    let mut last = 1;
    for _ in points.iter().skip(1) {
        mesh.add_triangle(0, last, last + 1);
        last += 1;
    }
    mesh.add_triangle(0, last, 1);
    mesh
}
