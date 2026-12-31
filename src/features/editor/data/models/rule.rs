use serde::{Deserialize, Serialize};

use super::{Animation, ObjectId, OwnId};
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiSwatch;

/// What an object does when something happens: when, if, then.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub id: ObjectId,
    /// The object that starts it.
    pub source: ObjectId,
    pub when: Event,
    /// It only happens if this is true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_if: Option<Condition>,
    pub then: Effect,
    /// The object that changes.
    pub target: ObjectId,
}

/// What can happen to an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Pressed,
    TurnedOn,
    TurnedOff,
    /// Its level moved, up or down.
    Changed,
    /// The test of the diagram began.
    Started,
}

impl Event {
    pub const ALL: [Self; 5] =
        [Self::Pressed, Self::TurnedOn, Self::TurnedOff, Self::Changed, Self::Started];
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Condition {
    pub object: ObjectId,
    pub check: Check,
}

/// A question about the level of an object, from 0 to 100.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    IsOn,
    IsOff,
    Above(f32),
    Below(f32),
}

impl Check {
    #[must_use]
    pub fn is_true(self, level: f32) -> bool {
        match self {
            Self::IsOn => level > 0.0,
            Self::IsOff => level <= 0.0,
            Self::Above(limit) => level > limit,
            Self::Below(limit) => level < limit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    TurnOn,
    TurnOff,
    Toggle,
    /// The same level as the object that started it.
    Copy,
    SetLevel(f32),
    Paint(YuragiSwatch),
    Show,
    Hide,
    Animate(Animation),
    /// Takes the look of another object, and of its group.
    Morph {
        into: ObjectId,
        seconds: f32,
        curve: YuragiCurve,
    },
}

impl Rule {
    /// Every object it speaks of.
    #[must_use]
    pub fn objects(&self) -> Vec<ObjectId> {
        let condition = self.only_if.map(|condition| condition.object);
        let into = if let Effect::Morph { into, .. } = self.then { Some(into) } else { None };
        [Some(self.source), Some(self.target), condition, into].into_iter().flatten().collect()
    }

    /// The same rule about other objects, or `None` when one is missing.
    #[must_use]
    pub fn moved(
        &self,
        id: ObjectId,
        find: impl Fn(ObjectId) -> Option<ObjectId>,
        own: impl Fn(OwnId) -> OwnId,
    ) -> Option<Self> {
        let only_if = match self.only_if {
            Some(condition) => Some(Condition { object: find(condition.object)?, ..condition }),
            None => None,
        };
        let (source, target) = (find(self.source)?, find(self.target)?);
        let then = match self.then {
            Effect::Morph { into, seconds, curve } => {
                Effect::Morph { into: find(into)?, seconds, curve }
            }
            Effect::Animate(animation) => Effect::Animate(animation.renumbered(own)),
            then => then,
        };
        Some(Self { id, source, target, only_if, then, ..self.clone() })
    }
}

impl Effect {
    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        match self {
            Self::Animate(animation) => animation.is_right(),
            Self::Morph { seconds, curve, .. } => {
                Animation { recipe: super::Recipe::Fade, seconds: *seconds, curve: *curve }
                    .is_right()
            }
            Self::SetLevel(level) => level.is_finite(),
            _ => true,
        }
    }
}
