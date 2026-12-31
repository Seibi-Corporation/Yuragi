use serde::{Deserialize, Serialize};

use super::Pose;
use crate::core::theme::YuragiCanvas;

/// Something of a pose that a formula can read and change. All of them are in
/// parts of a hundred, but the turn, which is in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotionProperty {
    X,
    Y,
    Width,
    Height,
    /// The width and the height.
    Size,
    Turn,
    Opacity,
}

/// A calculation. It only knows numbers: it cannot touch anything else.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Expression {
    Number(f32),
    /// The moment, from 0 to 1.
    Time,
    Property(MotionProperty),
    /// A name that a formula before this one gave.
    Name(String),
    Minus(Box<Self>),
    Join(Joint, Box<Self>, Box<Self>),
    Call(MotionFunction, Vec<Self>),
}

/// What goes between two numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Joint {
    Less,
    Greater,
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotionFunction {
    /// Of an angle in degrees.
    Sin,
    Cos,
    Abs,
    Sqrt,
    Floor,
    /// Goes up and down with no order, from 0 to 1, always the same way.
    Noise,
    Min,
    Max,
    /// What is left of a division.
    Rest,
    /// A number, the least and the most.
    Clamp,
    /// If the first is not zero, the second; and the third if it is.
    If,
}

impl MotionFunction {
    pub const ALL: [Self; 11] = [
        Self::Sin,
        Self::Cos,
        Self::Abs,
        Self::Sqrt,
        Self::Floor,
        Self::Noise,
        Self::Min,
        Self::Max,
        Self::Rest,
        Self::Clamp,
        Self::If,
    ];

    /// How many numbers it takes.
    #[must_use]
    pub const fn takes(self) -> usize {
        match self {
            Self::Sin | Self::Cos | Self::Abs | Self::Sqrt | Self::Floor | Self::Noise => 1,
            Self::Min | Self::Max | Self::Rest => 2,
            Self::Clamp | Self::If => 3,
        }
    }

    fn of(self, numbers: &[f32]) -> f32 {
        let number = |index: usize| numbers.get(index).copied().unwrap_or_default();
        let (a, b, c) = (number(0), number(1), number(2));
        match self {
            Self::Sin => a.to_radians().sin(),
            Self::Cos => a.to_radians().cos(),
            Self::Abs => a.abs(),
            Self::Sqrt => a.max(0.0).sqrt(),
            Self::Floor => a.floor(),
            Self::Noise => noise(a),
            Self::Min => a.min(b),
            Self::Max => a.max(b),
            Self::Rest => a.rem_euclid(b),
            Self::Clamp => a.max(b).min(c),
            Self::If if a.abs() > f32::EPSILON => b,
            Self::If => c,
        }
    }
}

/// Where the result of a formula goes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormulaTarget {
    Property(MotionProperty),
    Name(String),
}

/// `y = 10 * sin(t * 360)`: it is calculated at every moment, over the steps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Formula {
    pub target: FormulaTarget,
    pub value: Expression,
}

impl Formula {
    /// How many formulas an animation can have, and how deep each one goes.
    pub const MOST: usize = 32;
    pub const DEEPEST: usize = 24;

    /// The pose after all the formulas, in their order.
    #[must_use]
    pub fn apply(formulas: &[Self], pose: Pose, time: f32) -> Pose {
        let mut here = Moment { pose, time, names: Vec::new() };
        for formula in formulas {
            let value = here.value(&formula.value);
            // What makes no sense, as a division by zero, changes nothing.
            if !value.is_finite() {
                continue;
            }
            match &formula.target {
                FormulaTarget::Property(property) => property.set(&mut here.pose, value),
                FormulaTarget::Name(name) => here.names.push((name, value)),
            }
        }
        here.pose.within_limits()
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn are_right(formulas: &[Self]) -> bool {
        formulas.len() <= Self::MOST
            && formulas.iter().all(|formula| formula.value.is_right(Self::DEEPEST))
    }
}

/// What the formulas know at one moment.
struct Moment<'a> {
    pose: Pose,
    time: f32,
    names: Vec<(&'a str, f32)>,
}

impl Moment<'_> {
    fn value(&self, expression: &Expression) -> f32 {
        match expression {
            Expression::Number(number) => *number,
            Expression::Time => self.time,
            Expression::Property(property) => property.of(&self.pose),
            Expression::Name(name) => {
                let known = self.names.iter().rev().find(|(known, _)| known == name);
                known.map_or(0.0, |(_, value)| *value)
            }
            Expression::Minus(value) => -self.value(value),
            Expression::Join(joint, one, other) => joint.of(self.value(one), self.value(other)),
            Expression::Call(function, values) => {
                let mut numbers = [0.0; 3];
                for (number, value) in numbers.iter_mut().zip(values) {
                    *number = self.value(value);
                }
                function.of(&numbers)
            }
        }
    }
}

impl Joint {
    fn of(self, one: f32, other: f32) -> f32 {
        match self {
            Self::Less => f32::from(u8::from(one < other)),
            Self::Greater => f32::from(u8::from(one > other)),
            Self::Add => one + other,
            Self::Subtract => one - other,
            Self::Multiply => one * other,
            Self::Divide => one / other,
            Self::Power => one.powf(other),
        }
    }
}

impl Expression {
    fn is_right(&self, deep: usize) -> bool {
        let Some(deep) = deep.checked_sub(1) else { return false };
        match self {
            Self::Number(number) => number.is_finite(),
            Self::Time | Self::Property(_) | Self::Name(_) => true,
            Self::Minus(value) => value.is_right(deep),
            Self::Join(_, one, other) => one.is_right(deep) && other.is_right(deep),
            Self::Call(function, values) => {
                values.len() == function.takes() && values.iter().all(|value| value.is_right(deep))
            }
        }
    }
}

impl MotionProperty {
    fn of(self, pose: &Pose) -> f32 {
        let whole = YuragiCanvas::LEVEL_FULL;
        match self {
            Self::X => pose.offset.x * whole,
            Self::Y => pose.offset.y * whole,
            Self::Width | Self::Size => pose.scale.x * whole,
            Self::Height => pose.scale.y * whole,
            Self::Turn => pose.turn.to_degrees(),
            Self::Opacity => pose.opacity * whole,
        }
    }

    fn set(self, pose: &mut Pose, value: f32) {
        let part = value / YuragiCanvas::LEVEL_FULL;
        match self {
            Self::X => pose.offset.x = part,
            Self::Y => pose.offset.y = part,
            Self::Width => pose.scale.x = part,
            Self::Height => pose.scale.y = part,
            Self::Size => pose.scale = egui::Vec2::splat(part),
            Self::Turn => pose.turn = value.to_radians(),
            Self::Opacity => pose.opacity = part,
        }
    }
}

/// Hills with no order, and soft: it never jumps.
fn noise(place: f32) -> f32 {
    let low = place.floor();
    let along = place - low;
    let soft = along * along * (2.0 + 1.0 - 2.0 * along);
    egui::lerp(height(low)..=height(low + 1.0), soft)
}

/// The height of a hill: always the same for the same number.
#[expect(clippy::cast_possible_truncation, reason = "any whole number will do")]
fn height(place: f32) -> f32 {
    // The one of Knuth, which spreads neighbors far apart.
    const SPREAD: u32 = 2_654_435_761;
    let number = (place as i32).cast_unsigned().wrapping_mul(SPREAD);
    let number = (number ^ (number >> 15)).wrapping_mul(SPREAD);
    f32::from((number >> 16) as u16) / f32::from(u16::MAX)
}
