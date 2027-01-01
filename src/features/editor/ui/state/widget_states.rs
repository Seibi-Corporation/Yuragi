//! What the parts of a widget share: its states, and coming in one by one.

use egui::{Rect, Vec2};

use super::super::super::data::models::{Animation, ObjectId, Recipe, Shape, StateTag};
use super::super::super::data::services::Cue;
use super::EditorState;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiCanvas, YuragiMotion};

/// Who goes first when several come in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Order {
    #[default]
    AsDrawn,
    Backwards,
    LeftToRight,
    TopToBottom,
}

impl Order {
    pub const ALL: [Self; 4] =
        [Self::AsDrawn, Self::Backwards, Self::LeftToRight, Self::TopToBottom];

    fn sort(self, shapes: &mut [&Shape]) {
        match self {
            Self::AsDrawn => {}
            Self::Backwards => shapes.reverse(),
            Self::LeftToRight => {
                shapes.sort_by(|one, two| one.frame.center().x.total_cmp(&two.frame.center().x))
            }
            Self::TopToBottom => {
                shapes.sort_by(|one, two| one.frame.center().y.total_cmp(&two.frame.center().y))
            }
        }
    }
}

/// How several parts come in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parade {
    pub animation: Animation,
    /// Between one and the next.
    pub gap: f32,
    pub order: Order,
}

impl Default for Parade {
    fn default() -> Self {
        Self {
            animation: Animation::new(Recipe::Pop, YuragiMotion::NORMAL),
            gap: YuragiMotion::PARADE,
            order: Order::default(),
        }
    }
}

impl EditorState {
    /// The selected shapes with the ones of their groups: a widget is whole.
    #[must_use]
    pub fn selected_widget(&self) -> Vec<ObjectId> {
        let mut ids = Vec::new();
        for id in self.selected_shapes().flat_map(|shape| self.diagram.group_of(shape.id)) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }

    /// Goes to a state of the widget. What is changed next is of that state.
    pub fn show_state(&mut self, state: u32) {
        let ids = self.selected_widget();
        let was: Vec<_> = ids.iter().filter_map(|id| self.diagram.shape(*id).cloned()).collect();
        self.close_step();
        self.change(None, |diagram| diagram.show_state(&ids, state));
        self.close_step();
        let (seconds, curve) = (YuragiMotion::NORMAL, YuragiCurve::EASE_IN_OUT);
        self.stage.clear();
        let is_same =
            |was: &Shape| self.diagram.shape(was.id).is_some_and(|now| now.is_seen_as(was));
        for was in was.into_iter().filter(|was| !is_same(was)) {
            self.stage.follow(Cue::Morph { was: Box::new(was), seconds, curve }, &self.diagram);
        }
    }

    pub fn add_state(&mut self, name: &str) {
        let ids = self.selected_widget();
        self.change(None, |diagram| diagram.add_state(&ids, name));
    }

    pub fn rename_state(&mut self, tag: &StateTag) {
        let ids = self.selected_widget();
        self.change(Some(super::Change::StateName(tag.id)), |diagram| {
            diagram.rename_state(&ids, tag.id, &tag.name);
        });
    }

    pub fn remove_state(&mut self, state: u32) {
        let ids = self.selected_widget();
        self.change(None, |diagram| diagram.remove_state(&ids, state));
    }

    /// Puts the selected parts in the state that is seen, or takes them out.
    pub fn set_away(&mut self, is_away: bool) {
        let ids = self.selection.ids().to_vec();
        self.change(None, |diagram| {
            for id in ids {
                if let Some(shape) = diagram.shape_mut(id) {
                    shape.set_away(is_away);
                }
            }
        });
    }

    /// How far down something like this is free, in every state.
    pub(super) fn room_below(&self, from: Rect) -> Vec2 {
        // What goes by there in another state needs its place too.
        let others: Vec<_> =
            self.diagram.shapes().iter().flat_map(|shape| shape.places()).collect();
        let mut by = Vec2::DOWN * (from.height() + YuragiCanvas::ARRANGE_BESIDE);
        // With air around it, or they would look joined.
        let room = from.expand(YuragiCanvas::ARRANGE_BESIDE / 2.0);
        while others.iter().any(|other| other.intersects(room.translate(by))) {
            by += Vec2::DOWN * YuragiCanvas::SNAP;
        }
        by
    }

    /// Adds one more like the selected parts, under them, with the same lines
    /// and in every state.
    pub fn add_like(&mut self) {
        let frames = self.selected_shapes().map(|shape| shape.frame);
        let Some(from) = frames.reduce(Rect::union) else { return };
        let by = self.room_below(from);
        let copied = self.diagram.only(self.selection.ids());
        let ids = self.change(None, |diagram| {
            let new = diagram.insert(&copied, by);
            diagram.join_widget(&copied, &new);
            new
        });
        self.select(ids);
        self.camera.glide(|camera| camera.reveal(from.translate(by)));
    }

    /// Makes the selected parts come in one after another, and shows it.
    pub fn parade(&mut self, parade: Parade) {
        let ids = self.selected_widget();
        let mut shapes: Vec<_> = self.diagram.shapes().iter().map(AsRef::as_ref).collect();
        shapes.retain(|shape| ids.contains(&shape.id));
        parade.order.sort(&mut shapes);
        let mut delay = 0.0;
        let mut entrances = Vec::new();
        for shape in shapes {
            entrances.push((shape.id, Animation { delay, ..parade.animation }));
            delay = (delay + parade.gap).min(Animation::LONGEST);
        }
        self.change(None, |diagram| {
            for (id, entrance) in &entrances {
                if let Some(shape) = diagram.shape_mut(*id) {
                    shape.entrance = Some(*entrance);
                }
            }
        });
        for (id, entrance) in entrances {
            self.preview(id, entrance);
        }
    }

    pub fn set_name(&mut self, id: ObjectId, name: &str) {
        self.change(Some(super::Change::Name(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                name.clone_into(&mut shape.name);
            }
        });
    }

    pub fn set_words(&mut self, id: ObjectId, words: &str) {
        self.change(Some(super::Change::Words(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                words.clone_into(&mut shape.text);
            }
        });
    }

    pub fn set_asked(&mut self, id: ObjectId, is_asked: bool) {
        self.change(None, |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                shape.is_asked = is_asked;
            }
        });
    }
}
