//! What goes from one page to another while the diagram is used.

use super::super::super::data::models::{
    BlockKind, Diagram, Event, ObjectId, PageWay, ShapeKind, Slot,
};
use super::super::super::data::services::Player;
use super::{Camera, Change, EditorState};
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiMotion, YuragiSwatch};

/// A page that goes out at one side while another one comes in at the other.
#[derive(Debug, Clone)]
pub struct PageTurn {
    /// The one that goes.
    pub was: Diagram,
    pub camera: Camera,
    /// It goes to the left, or to the right when it is -1.
    side: f32,
    /// From 0 to 1.
    done: f32,
}

impl PageTurn {
    /// How far the one that goes is, and the one that comes, in widths of the
    /// view.
    #[must_use]
    pub fn places(&self) -> [f32; 2] {
        let part = YuragiCurve::EASE_IN_OUT.at(self.done);
        [-self.side * part, self.side * (1.0 - part)]
    }
}

impl EditorState {
    /// Another page is used in the place of this one. The test, or what is
    /// presented, goes on in it.
    pub fn turn_in_use(&mut self, way: PageWay) -> bool {
        let Some(page) = self.diagram.page_of(way) else { return false };
        let side = if page > self.diagram.page() { 1.0 } else { -1.0 };
        let Some(next) = self.diagram.turned_to(page) else { return false };
        self.drawn_page.get_or_insert(self.diagram.page_id());
        self.stage.clear();
        self.table = None;
        let was = std::mem::replace(&mut self.diagram, next);
        self.page_turn = Some(PageTurn { was, camera: self.camera, side, done: 0.0 });
        self.player = Some(Player::start(&self.diagram.shared()));
        if self.show.is_some() {
            self.room.rest();
            self.reel.time = 0.0;
            self.reel.is_playing = true;
        }
        self.fits_soon = true;
        self.follow_cues();
        true
    }

    /// The page where the person was drawing, when what is used ends.
    pub(super) fn go_back_to_drawing(&mut self) {
        self.page_turn = None;
        let Some(id) = self.drawn_page.take() else { return };
        let page = self.diagram.page_of(PageWay::To(id));
        if let Some(back) = page.and_then(|page| self.diagram.turned_to(page)) {
            self.diagram = back;
            self.fits_soon = true;
        }
    }

    #[must_use]
    pub const fn page_turn(&self) -> Option<&PageTurn> {
        self.page_turn.as_ref()
    }

    /// Lets the page go on. Says if it still moves.
    pub(super) fn go_on_turning(&mut self, seconds: f32, is_still: bool) -> bool {
        if let Some(turn) = &mut self.page_turn {
            turn.done += seconds / YuragiMotion::PAGE_TURN;
            if turn.done >= 1.0 || is_still {
                self.page_turn = None;
            }
        }
        self.page_turn.is_some()
    }

    /// Where an object goes when it is pressed, if that is all it does.
    #[must_use]
    pub fn link_of(&self, id: ObjectId) -> Option<PageWay> {
        self.diagram.link_of(id).map(|(_, way)| way)
    }

    /// Makes a link of an object, or takes it out. What else it does stays.
    pub fn set_link(&mut self, id: ObjectId, way: Option<PageWay>) {
        let old = self.diagram.link_of(id).map(|(script, _)| script);
        self.change(None, |diagram| {
            if let Some(old) = old {
                diagram.remove_script(old);
            }
            if let Some(to) = way {
                let script = diagram.add_script(id, Event::Pressed);
                let slot = Slot { script, within: None, index: 0 };
                diagram.add_block(slot, BlockKind::Turn { to });
            }
        });
    }

    pub fn set_web(&mut self, id: ObjectId, web: &str) {
        self.change(Some(Change::Web(id)), |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                web.clone_into(&mut shape.web);
            }
        });
    }

    /// Only for who draws, or for everybody.
    pub fn set_private(&mut self, is_private: bool) {
        let ids = self.selection.ids().to_vec();
        self.change(None, |diagram| {
            for id in ids {
                if let Some(shape) = diagram.shape_mut(id) {
                    shape.is_private = is_private;
                }
            }
        });
    }

    /// A note that is not presented nor exported. It opens to be written.
    pub fn add_note(&mut self) -> ObjectId {
        let id = self.add_shape(ShapeKind::Note, self.camera.center());
        self.change(None, |diagram| {
            if let Some(shape) = diagram.shape_mut(id) {
                (shape.is_private, shape.swatch) = (true, YuragiSwatch::Amber);
            }
        });
        self.start_text(id, None);
        id
    }
}
