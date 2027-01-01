use serde::{Deserialize, Serialize};

use super::{Animation, Check, Condition, Effect, ObjectId};
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiMotion;

/// One piece. The next one waits until it ends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Block {
    pub id: ObjectId,
    pub kind: BlockKind,
}

/// Another page, from the one that is seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageWay {
    Next,
    Before,
    /// Always the same one, wherever it is moved.
    To(u32),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKind {
    Do {
        target: ObjectId,
        effect: Effect,
    },
    /// To the right and down, in the units of the canvas.
    Move {
        target: ObjectId,
        by: [f32; 2],
        seconds: f32,
        curve: YuragiCurve,
    },
    Wait {
        seconds: f32,
    },
    /// Another page is seen, and used.
    Turn {
        to: PageWay,
    },
    Repeat {
        times: u16,
        blocks: Vec<Block>,
    },
    Forever {
        blocks: Vec<Block>,
    },
    If {
        condition: Condition,
        blocks: Vec<Block>,
        /// When it is not true. `None` is a piece without that part.
        otherwise: Option<Vec<Block>>,
    },
}

impl BlockKind {
    pub const MOST_TIMES: u16 = 1000;
    /// How far a piece can move an object, in the units of the canvas.
    pub const FARTHEST: f32 = YuragiMotion::FAR_AWAY;

    /// The lists of pieces it holds.
    pub fn lists(&self) -> impl Iterator<Item = &Vec<Block>> {
        let (first, second) = match self {
            Self::Repeat { blocks, .. } | Self::Forever { blocks } => (Some(blocks), None),
            Self::If { blocks, otherwise, .. } => (Some(blocks), otherwise.as_ref()),
            _ => (None, None),
        };
        first.into_iter().chain(second)
    }

    pub fn lists_mut(&mut self) -> impl Iterator<Item = &mut Vec<Block>> {
        let (first, second) = match self {
            Self::Repeat { blocks, .. } | Self::Forever { blocks } => (Some(blocks), None),
            Self::If { blocks, otherwise, .. } => (Some(blocks), otherwise.as_mut()),
            _ => (None, None),
        };
        first.into_iter().chain(second)
    }

    /// The objects it speaks of, without the ones of the pieces inside.
    #[must_use]
    pub fn objects(&self) -> Vec<ObjectId> {
        match self {
            Self::Do { target, effect: Effect::Morph { into, .. } } => vec![*target, *into],
            Self::Do { target, .. } | Self::Move { target, .. } => vec![*target],
            Self::If { condition, .. } => vec![condition.object],
            _ => Vec::new(),
        }
    }

    /// Changes each object for another one. Says if all of them were found.
    pub(super) fn rename(&mut self, find: &impl Fn(ObjectId) -> Option<ObjectId>) -> bool {
        let change = |id: &mut ObjectId| find(*id).map(|new| *id = new).is_some();
        match self {
            Self::Do { target, effect } => {
                let is_found = change(target);
                match effect {
                    Effect::Morph { into, .. } => change(into) && is_found,
                    _ => is_found,
                }
            }
            Self::Move { target, .. } => change(target),
            Self::If { condition, .. } => change(&mut condition.object),
            _ => true,
        }
    }

    #[must_use]
    pub const fn animation(&self) -> Option<&Animation> {
        if let Self::Do { effect: Effect::Animate(animation), .. } = self {
            Some(animation)
        } else {
            None
        }
    }

    /// What a file says can be anything. Without the pieces inside.
    fn is_right(&self) -> bool {
        let is_time = |seconds: f32| (0.0..=Animation::LONGEST).contains(&seconds);
        match self {
            Self::Do { effect, .. } => effect.is_right(),
            Self::Move { by, seconds, curve, .. } => {
                by.iter().all(|by| by.abs() <= Self::FARTHEST)
                    && is_time(*seconds)
                    && curve.is_finite()
                    && *curve == curve.within_limits()
            }
            Self::Wait { seconds } => is_time(*seconds),
            Self::Repeat { times, .. } => (1..=Self::MOST_TIMES).contains(times),
            Self::Forever { .. } | Self::Turn { .. } => true,
            Self::If { condition, .. } => match condition.check {
                Check::Above(limit) | Check::Below(limit) => limit.is_finite(),
                Check::IsOn | Check::IsOff => true,
            },
        }
    }
}

impl Block {
    /// How many pieces can be one inside the other.
    pub const DEEPEST: usize = 12;

    /// This piece and all the ones inside.
    pub fn visit<'a>(&'a self, see: &mut impl FnMut(&'a Self)) {
        see(self);
        for list in self.kind.lists() {
            list.iter().for_each(|block| block.visit(see));
        }
    }

    pub fn visit_mut(&mut self, change: &mut impl FnMut(&mut Self)) {
        change(self);
        for list in self.kind.lists_mut() {
            list.iter_mut().for_each(|block| block.visit_mut(change));
        }
    }

    /// How many go one inside the other, with this one.
    #[must_use]
    pub fn depth(&self) -> usize {
        let inside = self.kind.lists().flatten().map(Self::depth).max();
        inside.unwrap_or_default() + 1
    }

    pub(super) fn is_right(&self) -> bool {
        let mut is_right = true;
        self.visit(&mut |block| is_right &= block.kind.is_right());
        is_right
    }
}
