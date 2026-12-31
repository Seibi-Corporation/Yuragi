use egui::{Pos2, Rect, Vec2, vec2};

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
            Self::Widget(content) => content.bounds().map_or(Vec2::ZERO, |bounds| bounds.size()),
            Self::Chip(chip) => chip.size(),
        }
    }
}

impl EditorState {
    /// Adds something in the middle of the view, or beside what is there: it
    /// never falls over another figure.
    pub fn add_in_view(&mut self, object: &NewObject) {
        let center = self.clear_center(object.size());
        self.add_new(object, center);
        let ids = self.selection.ids();
        let frames = ids.iter().filter_map(|id| Some(self.diagram.shape(*id)?.frame));
        if let Some(frame) = frames.reduce(Rect::union) {
            self.camera.glide(|camera| camera.reveal(frame));
        }
    }

    fn clear_center(&self, size: Vec2) -> Pos2 {
        let middle = self.camera.center();
        let gap = Vec2::splat(YuragiCanvas::NEIGHBOR_GAP);
        let step = size + gap;
        let is_clear = |center: &Pos2| {
            let room = Rect::from_center_size(*center, size + gap / 2.0);
            self.diagram.shapes().iter().all(|shape| !shape.frame.intersects(room))
        };
        let rings = (1..=YuragiCanvas::PLACE_RINGS).flat_map(|ring| {
            AROUND.into_iter().map(move |way| middle + way * step * f32::from(ring))
        });
        let mut places = std::iter::once(middle).chain(rings);
        places.find(is_clear).unwrap_or(middle)
    }
}
