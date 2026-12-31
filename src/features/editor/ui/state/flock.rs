use std::collections::{BTreeMap, BTreeSet};

use egui::{Pos2, Rect, Vec2, emath::Rot2};

use super::super::super::data::models::{ObjectId, Pose, Shape, Trick, TrickWay, Whole};
use super::{Moment, Stage};

/// Several shapes that a person moves at once. Whatever happens to them,
/// happens to all as if they were one.
#[derive(Debug, Default)]
pub(super) struct Flock {
    /// Where the middle of all is from each one, and how large each one is.
    members: BTreeMap<ObjectId, (Vec2, Vec2)>,
    size: Vec2,
    /// The ones that are in a movement of all.
    joint: BTreeSet<ObjectId>,
    /// Where the pointer was.
    last: Option<Pos2>,
}

impl Flock {
    pub fn gather(&mut self, frames: &[(ObjectId, Rect)]) {
        let Some(all) = frames.iter().map(|(_, frame)| *frame).reduce(Rect::union) else { return };
        let member = |(id, frame): &(ObjectId, Rect)| {
            (*id, (all.center() - frame.center(), frame.size().max(Vec2::splat(1.0))))
        };
        self.members = frames.iter().map(member).collect();
        self.size = all.size();
    }

    pub fn join(&mut self, ids: &[ObjectId]) {
        if self.members.len() > 1 {
            self.joint.extend(ids.iter().filter(|id| self.members.contains_key(id)));
        }
    }

    /// It has a movement of its own from now on.
    pub fn leave(&mut self, id: ObjectId) {
        self.joint.remove(&id);
    }

    /// From one of them to the middle of all.
    pub fn arm(&self, id: ObjectId) -> Vec2 {
        self.members.get(&id).map_or(Vec2::ZERO, |(arm, _)| *arm)
    }

    /// The pose of all, as one of them has to have it.
    pub fn own(&self, id: ObjectId, pose: Pose) -> Pose {
        let Some((arm, size)) = self.members.get(&id).filter(|_| self.joint.contains(&id)) else {
            return pose;
        };
        // All turn and grow around the same middle.
        let from_middle = Rot2::from_angle(pose.turn) * (-*arm * pose.scale);
        let shift = *arm + pose.offset * self.size + from_middle;
        let is_first = self.joint.first() == Some(&id);
        let whole = Some(Whole { arm: *arm, size: self.size });
        let trick = pose.trick.and_then(|trick| match trick.kind.way() {
            TrickWay::Pieces => Some(Trick { whole, ..trick }),
            // What comes out of all comes out once.
            TrickWay::Particles | TrickWay::Mark => is_first.then_some(Trick { whole, ..trick }),
            TrickWay::Draw | TrickWay::Write => Some(trick),
        });
        Pose { offset: shift / *size, trick, ..pose }
    }
}

impl Stage {
    /// The pointer took them this far. What counts is how fast it goes, and not
    /// the steps of the grid.
    pub fn pull_to(&mut self, pointer: Pos2) {
        let last = self.flock.last.replace(pointer);
        let size = self.flock.size.min_elem().max(1.0);
        if let Some(last) = last {
            self.pull((pointer - last) / size);
        }
    }

    pub(super) const fn forget_pointer(&mut self) {
        self.flock.last = None;
    }

    /// Where a shape is seen with all that happens to it, so its lines go to it
    /// and not to the place where it rests.
    #[must_use]
    pub fn seen(&self, shape: &Shape) -> Rect {
        let frame = self.frame(shape);
        match self.moment(shape.id) {
            Some(Moment::Pose(pose)) => {
                let center = frame.center() + pose.offset * frame.size();
                Rect::from_center_size(center, frame.size() * pose.scale)
            }
            Some(Moment::Soft(body, arm)) => {
                let center = frame.center() + arm + body.moved(-arm);
                Rect::from_center_size(center, frame.size() * body.scale())
            }
            _ => frame,
        }
    }
}
