//! The panels around the canvas while the app is open.

use std::collections::{BTreeMap, BTreeSet};

use egui::{Pos2, Rect, Vec2, pos2, vec2};

use super::super::super::data::models::{Desk, DeskPlace, InspectorPart, PanelKind, PanelSpot};
use super::super::super::data::repositories::DeskRepository;
use crate::core::theme::YuragiSizes;

/// A panel that goes with the pointer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DraggedPanel {
    pub kind: PanelKind,
    /// Where it was taken, from its corner.
    pub grab: Vec2,
}

#[derive(Default)]
pub struct DeskState {
    desk: Desk,
    repository: Option<Box<dyn DeskRepository>>,
    /// The one that is seen where there are several.
    front: BTreeMap<DeskPlace, PanelKind>,
    /// The ones that were open in the last picture.
    known: BTreeSet<PanelKind>,
    dragged: Option<DraggedPanel>,
    /// The canvas and its panels, without the bars.
    pub room: Option<Rect>,
}

impl DeskState {
    #[must_use]
    pub fn load(repository: Box<dyn DeskRepository>) -> Self {
        Self { desk: repository.load(), repository: Some(repository), ..Self::default() }
    }

    #[must_use]
    pub fn spot(&self, kind: PanelKind) -> PanelSpot {
        self.desk.spot(kind)
    }

    #[must_use]
    pub fn is_usual(&self) -> bool {
        self.desk.is_usual()
    }

    #[must_use]
    pub fn is_part_open(&self, part: InspectorPart) -> bool {
        self.desk.is_open(part)
    }

    /// Opens or folds a section, and keeps it for the next time.
    pub fn open_part(&mut self, part: InspectorPart, is_open: bool) {
        self.desk.open(part, is_open);
        self.keep();
    }

    #[must_use]
    pub const fn dragged(&self) -> Option<DraggedPanel> {
        self.dragged
    }

    /// The panels that are open now. One that opens goes in front of the others
    /// of its place, except the selection, that comes and goes all the time.
    pub fn update(&mut self, open: &[PanelKind]) {
        for kind in open.iter().copied() {
            if !self.known.contains(&kind) && kind != PanelKind::Selection {
                self.bring(kind);
            }
        }
        self.known = open.iter().copied().collect();
    }

    /// The open ones of a place, in their order.
    #[must_use]
    pub fn at(&self, place: DeskPlace) -> Vec<PanelKind> {
        self.known.iter().copied().filter(|kind| self.spot(*kind).place == place).collect()
    }

    /// The one that is seen in a place.
    #[must_use]
    pub fn front(&self, place: DeskPlace) -> Option<PanelKind> {
        let kinds = self.at(place);
        let front = self.front.get(&place).copied().filter(|kind| kinds.contains(kind));
        front.or_else(|| kinds.first().copied())
    }

    pub fn bring(&mut self, kind: PanelKind) {
        self.front.insert(self.spot(kind).place, kind);
    }

    /// Changes something of a panel, and keeps it for the next time.
    fn change(&mut self, kind: PanelKind, change: impl FnOnce(&mut PanelSpot)) {
        let before = self.desk.clone();
        self.desk.change(kind, change);
        if self.desk != before {
            self.keep();
        }
    }

    fn keep(&self) {
        if let Some(repository) = &self.repository {
            repository.save(&self.desk);
        }
    }

    pub fn put(&mut self, kind: PanelKind, place: DeskPlace) {
        self.change(kind, |spot| {
            if spot.place != place {
                // A width says nothing of how tall it should be.
                (spot.place, spot.size) = (place, None);
            }
        });
        self.bring(kind);
    }

    /// Leaves it over the canvas.
    pub fn put_loose(&mut self, kind: PanelKind, frame: Rect) {
        let frame = self.inside(frame);
        self.change(kind, |spot| {
            spot.place = DeskPlace::Loose;
            spot.frame =
                Some([frame.min.x, frame.min.y, frame.width(), frame.height()].map(f32::round));
        });
    }

    pub fn resize(&mut self, kind: PanelKind, size: f32) {
        let size = self.size_within(kind, size);
        self.change(kind, |spot| spot.size = Some(size.round()));
    }

    pub fn hide(&mut self, kind: PanelKind, is_hidden: bool) {
        self.change(kind, |spot| spot.is_hidden = is_hidden);
    }

    /// Everything as it came.
    pub fn reset(&mut self) {
        self.desk = Desk::default();
        self.front.clear();
        self.keep();
    }

    /// As wide, or as tall, as it is at its side. `usual` is for the timeline,
    /// that grows with what it has.
    #[must_use]
    pub fn size(&self, kind: PanelKind, usual: f32) -> f32 {
        self.size_within(kind, self.spot(kind).size.unwrap_or(usual))
    }

    /// How wide it can be at a side: the canvas and the one of the other side
    /// need their part of what is left.
    #[must_use]
    pub fn beside(&self, place: DeskPlace, kind: PanelKind, size: f32, left: f32) -> f32 {
        let other = if place == DeskPlace::Left { self.front(DeskPlace::Right) } else { None };
        let other = other.map_or(0.0, Self::least);
        let most = left - other - YuragiSizes::CANVAS_LEAST;
        if place == DeskPlace::Bottom { size } else { size.min(most.max(Self::least(kind))) }
    }

    /// Neither so small that it is not used, nor so large that the canvas goes.
    fn size_within(&self, kind: PanelKind, size: f32) -> f32 {
        let room = self.room.map_or(vec2(size, size) * 2.0, |room| room.size());
        let is_low = self.spot(kind).place == DeskPlace::Bottom;
        let (least, most) = if is_low {
            (YuragiSizes::DESK_LOW, room.y * YuragiSizes::DESK_MOST)
        } else {
            (Self::least(kind), room.x * YuragiSizes::DESK_MOST)
        };
        size.clamp(least.min(most), most)
    }

    const fn least(kind: PanelKind) -> f32 {
        match kind {
            PanelKind::Shapes => YuragiSizes::SHAPES_PANEL,
            PanelKind::Selection | PanelKind::Layers => YuragiSizes::INSPECTOR,
            PanelKind::Blocks | PanelKind::Film => YuragiSizes::DESK_WIDE,
        }
    }

    /// Where it is while it is loose: where it was left, or beside its place.
    #[must_use]
    pub fn loose_frame(&self, kind: PanelKind) -> Rect {
        let frame = self.spot(kind).loose_frame();
        self.inside(frame.unwrap_or_else(|| {
            let corner = self.room.map_or(Pos2::ZERO, |room| room.min);
            let size = vec2(Self::least(kind), YuragiSizes::DESK_TALL);
            Rect::from_min_size(corner + Vec2::splat(YuragiSizes::DESK_ASIDE), size)
        }))
    }

    /// All of it is over the canvas, also when the window gets smaller.
    fn inside(&self, frame: Rect) -> Rect {
        let Some(room) = self.room else { return frame };
        let size = frame.size().max(Vec2::splat(YuragiSizes::SHAPES_PANEL)).min(room.size());
        let most = room.max - size;
        let corner = pos2(
            frame.min.x.clamp(room.min.x, most.x.max(room.min.x)),
            frame.min.y.clamp(room.min.y, most.y.max(room.min.y)),
        );
        Rect::from_min_size(corner, size)
    }

    pub const fn take(&mut self, kind: PanelKind, grab: Vec2) {
        self.dragged = Some(DraggedPanel { kind, grab });
    }

    pub const fn cancel(&mut self) {
        self.dragged = None;
    }

    /// Where the panel would be left now: a side of the room that the pointer is
    /// near to, or over the canvas.
    #[must_use]
    pub fn target(&self, pointer: Pos2) -> Option<(DeskPlace, Rect)> {
        let (dragged, room) = (self.dragged?, self.room?);
        let near = YuragiSizes::DESK_NEAR;
        let kind = dragged.kind;
        let wide = Self::least(kind).min(room.width() * YuragiSizes::DESK_MOST);
        Some(if pointer.x < room.left() + near {
            (DeskPlace::Left, room.with_max_x(room.left() + wide))
        } else if pointer.x > room.right() - near {
            (DeskPlace::Right, room.with_min_x(room.right() - wide))
        } else if pointer.y > room.bottom() - near {
            let tall = YuragiSizes::DESK_LOW.max(room.height() / f32::from(3_u8));
            (DeskPlace::Bottom, room.with_min_y(room.bottom() - tall))
        } else {
            let size = self.loose_frame(kind).size();
            // One that was wider is held by its middle.
            let Vec2 { x, y } = dragged.grab;
            let grab = vec2(if x < size.x { x } else { size.x / 2.0 }, y);
            (DeskPlace::Loose, self.inside(Rect::from_min_size(pointer - grab, size)))
        })
    }

    /// Leaves the panel that goes with the pointer.
    pub fn leave(&mut self, pointer: Pos2) {
        let target = self.target(pointer);
        let Some(dragged) = self.dragged.take() else { return };
        match target {
            Some((DeskPlace::Loose, frame)) => self.put_loose(dragged.kind, frame),
            Some((place, _)) => self.put(dragged.kind, place),
            None => {}
        }
    }
}
