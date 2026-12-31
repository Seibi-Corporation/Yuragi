use super::super::super::data::models::{BlockKind, Effect, FilmPiece, ObjectId};
use super::EditorState;
use crate::core::motion::YuragiCurve;

/// Whose curve is edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveTarget {
    Entrance(ObjectId),
    Block(ObjectId),
    /// A movement or a point of the timeline.
    Film(FilmPiece),
}

/// A curve on the table of its editor. Nothing changes until it is used.
#[derive(Debug, Clone, PartialEq)]
pub struct CurveEditing {
    pub target: CurveTarget,
    pub curve: YuragiCurve,
    /// The one that is being written, to keep it.
    pub name: String,
}

impl EditorState {
    #[must_use]
    pub const fn curve_editing(&self) -> Option<&CurveEditing> {
        self.curve_editing.as_ref()
    }

    pub const fn curve_editing_mut(&mut self) -> Option<&mut CurveEditing> {
        self.curve_editing.as_mut()
    }

    pub fn edit_curve(&mut self, target: CurveTarget, curve: YuragiCurve) {
        self.curve_editing = Some(CurveEditing { target, curve, name: String::new() });
    }

    pub fn cancel_curve(&mut self) {
        self.curve_editing = None;
    }

    /// Puts the curve where it was asked for.
    pub fn use_curve(&mut self) {
        let Some(CurveEditing { target, curve, .. }) = self.curve_editing.take() else { return };
        self.history.close_step();
        match target {
            CurveTarget::Entrance(id) => {
                let entrance = self.diagram.shape(id).and_then(|shape| shape.entrance);
                if let Some(mut entrance) = entrance {
                    entrance.curve = curve;
                    self.set_entrance(id, Some(entrance));
                }
            }
            CurveTarget::Film(piece @ FilmPiece::Point(..)) => {
                self.change_point(piece, |point| point.curve = curve);
            }
            CurveTarget::Film(piece) => {
                self.reel.selected = Some(piece);
                self.change_clip(|clip| clip.animation.curve = curve);
            }
            CurveTarget::Block(id) => {
                let Some(mut kind) = self.diagram.block(id).map(|block| block.kind.clone()) else {
                    return;
                };
                match &mut kind {
                    BlockKind::Do { effect: Effect::Animate(animation), .. } => {
                        animation.curve = curve;
                    }
                    BlockKind::Do { effect: Effect::Morph { curve: kept, .. }, .. }
                    | BlockKind::Move { curve: kept, .. } => *kept = curve,
                    _ => return,
                }
                self.set_block(id, kind);
            }
        }
    }
}
