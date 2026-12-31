use egui::Vec2;
use serde::{Deserialize, Serialize};

use super::{Film, ObjectId, Pose, Track};
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiMotion, YuragiSwatch};

/// Something of an object that changes along the time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilmProperty {
    Opacity,
    Size,
    X,
    Y,
    Turn,
    /// The number of a color in the palette.
    Color,
}

impl FilmProperty {
    pub const ALL: [Self; 6] =
        [Self::Opacity, Self::Size, Self::X, Self::Y, Self::Turn, Self::Color];

    /// What it can be, in the units that a person reads: parts of a hundred,
    /// pixels and degrees.
    #[must_use]
    pub const fn limits(self) -> [f32; 2] {
        match self {
            Self::Opacity => [0.0, YuragiMotion::HUNDRED],
            Self::Size => [0.0, YuragiMotion::HUNDRED * Pose::LARGEST],
            Self::X | Self::Y => [-YuragiMotion::FILM_FARTHEST, YuragiMotion::FILM_FARTHEST],
            Self::Turn => [-YuragiMotion::FILM_MOST_TURN, YuragiMotion::FILM_MOST_TURN],
            Self::Color => [0.0, (YuragiSwatch::ALL.len() - 1) as f32],
        }
    }

    /// How it is when nothing changes it.
    #[must_use]
    pub const fn rest(self) -> f32 {
        match self {
            Self::Opacity | Self::Size => YuragiMotion::HUNDRED,
            Self::X | Self::Y | Self::Turn | Self::Color => 0.0,
        }
    }

    #[must_use]
    pub fn within(self, value: f32) -> f32 {
        let [least, most] = self.limits();
        let value = value.clamp(least, most);
        if self == Self::Color { value.round() } else { value }
    }
}

/// The value of a property at a moment, and the curve that brings it there.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FilmPoint {
    /// Never repeats in its line.
    pub id: u32,
    pub time: f32,
    pub value: f32,
    pub curve: YuragiCurve,
}

/// The way of a property along the time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilmLine {
    pub property: FilmProperty,
    /// In their order.
    pub points: Vec<FilmPoint>,
}

/// The color of an object: from one to another, and how much of the second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tint {
    pub from: YuragiSwatch,
    pub to: YuragiSwatch,
    pub done: f32,
}

impl FilmLine {
    pub const MOST_POINTS: usize = 1024;

    /// The points at each side of a moment, and how much of the way is done.
    fn around(&self, time: f32) -> Option<(FilmPoint, FilmPoint, f32)> {
        let after = self.points.iter().position(|point| point.time > time);
        let last = *self.points.last()?;
        let Some(after) = after else { return Some((last, last, 1.0)) };
        let to = self.points[after];
        let Some(before) = after.checked_sub(1) else { return Some((to, to, 1.0)) };
        let from = self.points[before];
        let along = (time - from.time) / (to.time - from.time).max(f32::EPSILON);
        Some((from, to, to.curve.at(along)))
    }

    /// Before the first point it is as in it, and after the last one too.
    #[must_use]
    pub fn value(&self, time: f32) -> f32 {
        let around = self.around(time);
        around.map_or(self.property.rest(), |(from, to, done)| {
            // A color goes from one to the other, and not by the ones between.
            if self.property == FilmProperty::Color {
                return if done < 0.5 { from.value } else { to.value };
            }
            egui::lerp(from.value..=to.value, done)
        })
    }

    fn tint(&self, time: f32) -> Option<Tint> {
        let (from, to, done) = self.around(time)?;
        let swatch =
            |value: f32| YuragiSwatch::ALL.get(value.round() as usize).copied().unwrap_or_default();
        Some(Tint { from: swatch(from.value), to: swatch(to.value), done: done.clamp(0.0, 1.0) })
    }

    #[must_use]
    pub fn point(&self, id: u32) -> Option<&FilmPoint> {
        self.points.iter().find(|point| point.id == id)
    }

    pub fn point_mut(&mut self, id: u32) -> Option<&mut FilmPoint> {
        self.points.iter_mut().find(|point| point.id == id)
    }

    /// The value at this moment from now on. Returns the number of its point.
    pub fn set(&mut self, time: f32, value: f32) -> u32 {
        let time = Film::on_frame(time);
        let value = self.property.within(value);
        let near = Film::FRAME / 2.0;
        if let Some(point) = self.points.iter_mut().find(|one| (one.time - time).abs() < near) {
            point.value = value;
            return point.id;
        }
        let last = self.points.iter().map(|point| point.id).max();
        let id = last.map_or(0, |last| last.saturating_add(1));
        self.points.push(FilmPoint { id, time, value, curve: YuragiCurve::EASE_IN_OUT });
        self.sort();
        id
    }

    pub(super) fn sort(&mut self) {
        self.points.sort_by(|a, b| a.time.total_cmp(&b.time));
    }

    pub(super) fn is_right(&self) -> bool {
        let [least, most] = self.property.limits();
        let mut ids: Vec<_> = self.points.iter().map(|point| point.id).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.len() == self.points.len()
            && (1..=Self::MOST_POINTS).contains(&self.points.len())
            && self.points.is_sorted_by(|a, b| a.time <= b.time)
            && self.points.iter().all(|point| {
                (0.0..=Film::LONGEST).contains(&point.time)
                    && (least..=most).contains(&point.value)
                    && point.curve.is_finite()
                    && point.curve == point.curve.within_limits()
            })
    }
}

impl Track {
    #[must_use]
    pub fn line(&self, property: FilmProperty) -> Option<&FilmLine> {
        self.lines.iter().find(|line| line.property == property)
    }

    pub fn line_mut(&mut self, property: FilmProperty) -> Option<&mut FilmLine> {
        self.lines.iter_mut().find(|line| line.property == property)
    }

    /// What a property is at a moment, if something says it.
    #[must_use]
    pub fn value(&self, property: FilmProperty, time: f32) -> Option<f32> {
        self.line(property).map(|line| line.value(time))
    }

    /// Gives a value to a property at a moment. Returns the number of its
    /// point, or nothing when there are too many.
    pub fn set_value(&mut self, property: FilmProperty, time: f32, value: f32) -> Option<u32> {
        if self.line(property).is_none() {
            self.lines.push(FilmLine { property, points: Vec::new() });
            self.lines.sort_by_key(|line| line.property);
        }
        let line = self.line_mut(property)?;
        (line.points.len() < FilmLine::MOST_POINTS).then(|| line.set(time, value))
    }

    /// What the lines do to an object of this size.
    pub(super) fn lines_pose(&self, time: f32, size: Vec2) -> Pose {
        let value =
            |property: FilmProperty| self.value(property, time).unwrap_or_else(|| property.rest());
        let part = |property| value(property) / YuragiMotion::HUNDRED;
        let away = Vec2::new(value(FilmProperty::X), value(FilmProperty::Y));
        Pose {
            offset: away / size.max(Vec2::splat(1.0)),
            scale: Vec2::splat(part(FilmProperty::Size).max(0.0)),
            turn: value(FilmProperty::Turn).to_radians(),
            opacity: part(FilmProperty::Opacity).clamp(0.0, 1.0),
            trick: None,
        }
    }
}

impl Film {
    /// The color of an object at a moment, if the timeline says it.
    #[must_use]
    pub fn tint(&self, object: ObjectId, time: f32) -> Option<Tint> {
        self.track(object)?.line(FilmProperty::Color)?.tint(time)
    }
}
