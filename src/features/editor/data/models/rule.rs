use serde::{Deserialize, Serialize};

use super::{Animation, Noise, ObjectId};
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiSwatch;

/// How the first files wrote what an object does: when, if, then. Now it is a
/// `Script`, and this is still a short way to make one.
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
    /// A person takes it somewhere else. It happens again and again on the way.
    Dragged,
    Dropped,
}

impl Event {
    pub const ALL: [Self; 7] = [
        Self::Pressed,
        Self::Dragged,
        Self::Dropped,
        Self::TurnedOn,
        Self::TurnedOff,
        Self::Changed,
        Self::Started,
    ];

    /// It can happen to anything, and not only to the parts with a level.
    #[must_use]
    pub const fn is_of_all(self) -> bool {
        matches!(self, Self::Pressed | Self::Dragged | Self::Dropped | Self::Started)
    }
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
    /// The next piece does not wait for it. `volume` in parts of a hundred.
    Sound {
        noise: Noise,
        volume: f32,
    },
    /// Takes the look of another object, and of its group.
    Morph {
        into: ObjectId,
        seconds: f32,
        curve: YuragiCurve,
    },
    /// Goes from one state of its widget to the next one, and around.
    NextState {
        seconds: f32,
        curve: YuragiCurve,
    },
    /// The other way around.
    PreviousState {
        seconds: f32,
        curve: YuragiCurve,
    },
    /// Goes through all the states of its widget, until the last one. `rests`
    /// is how long it stays in each one.
    EachState {
        seconds: f32,
        rests: f32,
        curve: YuragiCurve,
    },
    /// Goes to another state of its widget.
    GoTo {
        state: u32,
        seconds: f32,
        curve: YuragiCurve,
    },
}

impl Effect {
    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        match self {
            Self::Animate(animation) => animation.is_right(),
            Self::Morph { seconds, curve, .. }
            | Self::GoTo { seconds, curve, .. }
            | Self::NextState { seconds, curve }
            | Self::PreviousState { seconds, curve }
            | Self::EachState { seconds, curve, .. } => {
                let like = Animation::new(super::Recipe::Fade, *seconds);
                let rests = if let Self::EachState { rests, .. } = self { *rests } else { 0.0 };
                Animation { curve: *curve, ..like }.is_right()
                    && (0.0..=Animation::LONGEST).contains(&rests)
            }
            Self::SetLevel(level) => level.is_finite(),
            Self::Sound { volume, .. } => (0.0..=Noise::LOUDEST).contains(volume),
            _ => true,
        }
    }
}
