use egui::{Rect, Vec2};
use serde::{Deserialize, Serialize};

use super::{Diagram, Drawing, ObjectId, Shape, ShapeKind};
use crate::core::theme::YuragiSwatch;

/// A state of a widget, as on or off. Its number is the same in all its parts,
/// and zero is the one it was drawn in first.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct StateTag {
    pub id: u32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

/// How a shape is in one state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub tag: StateTag,
    pub(super) kind: ShapeKind,
    /// Left, top, right and bottom.
    pub(super) frame: [f32; 4],
    #[serde(default)]
    pub(super) color: YuragiSwatch,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub(super) text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) drawing: Option<Drawing>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_away: bool,
}

/// The states of a shape: the one that is seen, and how it is in the others.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Looks {
    pub(super) now: StateTag,
    pub(super) kept: Vec<Look>,
    /// In this state it is not seen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    is_away: bool,
}

impl Looks {
    /// Only the first state.
    pub const NONE: Self =
        Self { now: StateTag { id: 0, name: String::new() }, kept: Vec::new(), is_away: false };

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.kept.is_empty() && !self.is_away
    }

    /// The state that is seen.
    #[must_use]
    pub const fn now(&self) -> u32 {
        self.now.id
    }

    fn tags(&self) -> impl Iterator<Item = &StateTag> {
        std::iter::once(&self.now).chain(self.kept.iter().map(|look| &look.tag))
    }

    pub(super) fn translate(&mut self, by: Vec2) {
        for look in &mut self.kept {
            look.frame = [0, 1, 2, 3].map(|one| look.frame[one] + by[one % 2]);
        }
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self, has_picture: bool) -> bool {
        let is_look = |look: &Look| {
            let [left, top, right, bottom] = look.frame;
            let is_drawing = look.drawing.as_ref().is_some_and(Drawing::is_right);
            look.frame.iter().all(|side| side.is_finite())
                && right > left
                && bottom > top
                && is_drawing == (look.kind == ShapeKind::Drawing)
                && (look.kind != ShapeKind::Picture || has_picture)
        };
        let mut ids: Vec<_> = self.tags().map(|tag| tag.id).collect();
        ids.sort_unstable();
        ids.windows(2).all(|pair| pair[0] != pair[1]) && self.kept.iter().all(is_look)
    }
}

impl Shape {
    fn look(&self) -> Look {
        let (min, max) = (self.frame.min, self.frame.max);
        Look {
            tag: self.looks.now.clone(),
            kind: self.kind,
            frame: [min.x, min.y, max.x, max.y],
            color: self.swatch,
            text: self.text.clone(),
            drawing: self.drawing.clone(),
            is_away: self.looks.is_away,
        }
    }

    /// Goes to another state, and keeps how it was in this one. The first time
    /// it is the same in both.
    fn show(&mut self, tag: &StateTag) {
        if self.looks.now.id == tag.id {
            return;
        }
        let was = self.look();
        let new = self.looks.kept.iter().position(|look| look.tag.id == tag.id);
        let new = new.map(|index| self.looks.kept.remove(index));
        self.looks.kept.push(was);
        self.looks.now = tag.clone();
        if let Some(Look {
            kind,
            frame: [left, top, right, bottom],
            color,
            text,
            drawing,
            is_away,
            ..
        }) = new
        {
            self.kind = kind;
            self.frame = Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom));
            self.swatch = color;
            self.text = text;
            self.drawing = drawing;
            self.looks.is_away = is_away;
        }
    }

    /// It looks the same as another one, whatever their states are.
    #[must_use]
    pub fn is_seen_as(&self, other: &Self) -> bool {
        let look = |shape: &Self| (shape.kind, shape.frame, shape.swatch, shape.is_away());
        look(self) == look(other) && self.text == other.text && self.drawing == other.drawing
    }

    /// Where it is in each of its states, without the ones where it is not.
    pub fn places(&self) -> impl Iterator<Item = Rect> {
        let kept = self.looks.kept.iter().filter(|look| !look.is_away);
        let kept = kept.map(|look| {
            let [left, top, right, bottom] = look.frame;
            Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom))
        });
        kept.chain((!self.is_away()).then_some(self.frame))
    }

    /// In the state that is seen, it is not there.
    #[must_use]
    pub const fn is_away(&self) -> bool {
        self.looks.is_away
    }

    pub const fn set_away(&mut self, is_away: bool) {
        self.looks.is_away = is_away;
    }

    /// Moves it in all its states.
    pub fn translate(&mut self, by: Vec2) {
        self.frame = self.frame.translate(by);
        self.looks.translate(by);
    }
}

/// The states of some shapes, which are the parts of one widget.
impl Diagram {
    /// Every state, with the first one first.
    #[must_use]
    pub fn states(&self, ids: &[ObjectId]) -> Vec<StateTag> {
        let mut tags = vec![StateTag::default()];
        for tag in self.parts(ids).flat_map(|shape| shape.looks.tags()) {
            if tags.iter().all(|other| other.id != tag.id) {
                tags.push(tag.clone());
            }
        }
        tags.sort_by_key(|tag| tag.id);
        tags
    }

    /// The one that is seen.
    #[must_use]
    pub fn state_now(&self, ids: &[ObjectId]) -> StateTag {
        let now = self.parts(ids).map(|shape| &shape.looks.now);
        now.max_by_key(|tag| tag.id).cloned().unwrap_or_default()
    }

    fn parts(&self, ids: &[ObjectId]) -> impl Iterator<Item = &Shape> {
        ids.iter().filter_map(|id| self.shape(*id))
    }

    pub fn show_state(&mut self, ids: &[ObjectId], id: u32) {
        let Some(tag) = self.states(ids).into_iter().find(|tag| tag.id == id) else { return };
        for id in ids {
            if let Some(shape) = self.shapes.get_mut(*id) {
                shape.show(&tag);
            }
        }
    }

    /// Adds a state that starts like the one that is seen, and goes to it. It
    /// goes right after it, and the next ones make room.
    pub fn add_state(&mut self, ids: &[ObjectId], name: &str) -> u32 {
        let new = self.state_now(ids).id.saturating_add(1);
        if self.states(ids).iter().any(|tag| tag.id == new) {
            self.number_states(ids, |id| if id >= new { id.saturating_add(1) } else { id });
        }
        self.copy_lines(ids, new - 1, new);
        let tag = StateTag { id: new, name: name.to_owned() };
        for id in ids {
            if let Some(shape) = self.shapes.get_mut(*id) {
                shape.show(&tag);
            }
        }
        new
    }

    pub fn rename_state(&mut self, ids: &[ObjectId], id: u32, name: &str) {
        for one in ids {
            if let Some(shape) = self.shapes.get_mut(*one) {
                let kept = shape.looks.kept.iter_mut().map(|look| &mut look.tag);
                let mut tags = kept.chain([&mut shape.looks.now]);
                if let Some(tag) = tags.find(|tag| tag.id == id) {
                    name.clone_into(&mut tag.name);
                }
            }
        }
    }

    /// Takes a state out. The first one always stays.
    pub fn remove_state(&mut self, ids: &[ObjectId], id: u32) {
        if id == 0 {
            return;
        }
        if self.state_now(ids).id == id {
            self.show_state(ids, 0);
        }
        for one in ids {
            if let Some(shape) = self.shapes.get_mut(*one) {
                shape.looks.kept.retain(|look| look.tag.id != id);
            }
        }
        self.copy_lines(ids, id, 0);
    }
}
