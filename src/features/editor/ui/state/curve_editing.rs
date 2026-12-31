use super::super::super::data::models::{Effect, ObjectId};
use super::EditorState;
use crate::core::motion::YuragiCurve;

/// Whose curve is edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveTarget {
    Entrance(ObjectId),
    Rule(ObjectId),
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
            CurveTarget::Rule(id) => {
                let rule = self.diagram.rules().iter().find(|rule| rule.id == id).cloned();
                let Some(mut rule) = rule else { return };
                match &mut rule.then {
                    Effect::Animate(animation) => animation.curve = curve,
                    Effect::Morph { curve: kept, .. } => *kept = curve,
                    _ => return,
                }
                self.set_rule(&rule);
            }
        }
    }
}
