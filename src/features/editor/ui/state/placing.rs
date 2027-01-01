use egui::{Pos2, Rect, Vec2, vec2};

use super::super::super::data::models::{Cube, ShapeKind};
use super::super::super::data::services::{cell_at, corner_of};
use super::{EditorState, NewObject};
use crate::core::theme::YuragiCanvas;

/// Where it is looked for around the middle: at the sides first, as one reads.
const AROUND: [Vec2; 8] = [
    vec2(1.0, 0.0),
    vec2(-1.0, 0.0),
    vec2(0.0, 1.0),
    vec2(0.0, -1.0),
    vec2(1.0, 1.0),
    vec2(-1.0, 1.0),
    vec2(1.0, -1.0),
    vec2(-1.0, -1.0),
];

impl NewObject {
    /// The room that it takes.
    fn size(&self) -> Vec2 {
        match self {
            Self::Shape(kind) | Self::Filled(kind, _) => kind.size(),
            Self::Widget(content) | Self::Pieces(content) => {
                content.bounds().map_or(Vec2::ZERO, |bounds| bounds.size())
            }
            Self::Chip(chip) => chip.size(),
            Self::Cube(_) => Cube::size(),
            Self::Story(_) => ShapeKind::Story.size(),
            Self::Tech(_) => ShapeKind::Tech.size(),
        }
    }
}

impl EditorState {
    /// Adds something in the middle of the view, or beside what is there: it
    /// never falls over another figure.
    pub fn add_in_view(&mut self, object: &NewObject) {
        let center = self.clear_center(object);
        self.add_new(object, center);
        let ids = self.selection.ids();
        let frames = ids.iter().filter_map(|id| Some(self.diagram.shape(*id)?.frame));
        if let Some(frame) = frames.reduce(Rect::union) {
            let size = frame.size() * self.camera.zoom();
            let view = self.camera.view();
            let fits = size.x <= view.width() && size.y <= view.height();
            self.camera.glide(|camera| {
                // A template can be larger than what is in view.
                if fits { camera.reveal(frame) } else { camera.fit(frame) }
            });
        }
    }

    fn clear_center(&self, object: &NewObject) -> Pos2 {
        let size = object.size();
        let mut middle = self.camera.center();
        if matches!(object, NewObject::Cube(_)) {
            let corner = corner_of(cell_at(middle - size / 2.0));
            middle = corner + size / 2.0;
        }
        // The cubes go one beside another.
        let is_cube = matches!(object, NewObject::Cube(_));
        let gap = if is_cube { 0.0 } else { YuragiCanvas::NEIGHBOR_GAP };
        let gap = Vec2::splat(gap);
        let step = size + gap;
        let is_clear = |center: &Pos2| {
            let room = Rect::from_center_size(*center, size + gap / 2.0).shrink(1.0);
            self.diagram.shapes().iter().all(|shape| !shape.frame.intersects(room))
        };
        let rings = (1..=YuragiCanvas::PLACE_RINGS).flat_map(|ring| {
            AROUND.into_iter().map(move |way| middle + way * step * f32::from(ring))
        });
        let mut places = std::iter::once(middle).chain(rings);
        places.find(is_clear).unwrap_or(middle)
    }
}
