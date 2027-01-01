use serde::{Deserialize, Serialize};

use crate::core::theme::YuragiSwatch;

/// What an end of a connector has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tip {
    #[default]
    None,
    Arrow,
    Open,
    /// Empty: the other one is more general.
    Triangle,
    /// Empty: it has the other one.
    Diamond,
    /// It is made of the other one.
    FilledDiamond,
    Circle,
    Cross,
    One,
    Many,
    OneOrMany,
    ZeroOrOne,
    ZeroOrMany,
}

impl Tip {
    pub const ALL: [Self; 13] = [
        Self::None,
        Self::Arrow,
        Self::Open,
        Self::Triangle,
        Self::Diamond,
        Self::FilledDiamond,
        Self::Circle,
        Self::Cross,
        Self::One,
        Self::Many,
        Self::OneOrMany,
        Self::ZeroOrOne,
        Self::ZeroOrMany,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineStyle {
    #[default]
    Solid,
    Dashed,
    Dotted,
    Thick,
}

impl LineStyle {
    pub const ALL: [Self; 4] = [Self::Solid, Self::Dashed, Self::Dotted, Self::Thick];
}

/// How a connector goes from one shape to the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineWay {
    #[default]
    Square,
    Straight,
    Curved,
}

impl LineWay {
    pub const ALL: [Self; 3] = [Self::Square, Self::Straight, Self::Curved];
}

/// How a connector is seen, and what it says.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectorLook {
    pub start: Tip,
    /// Without one, it is the usual: an arrow, or nothing in a circuit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Tip>,
    pub line: LineStyle,
    pub way: LineWay,
    /// Without one, it is the one of the lines of the theme.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<YuragiSwatch>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub words: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub start_words: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub end_words: String,
    /// The states of its widget where it is not seen.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub away: Vec<u32>,
}

impl ConnectorLook {
    #[must_use]
    pub fn is_usual(&self) -> bool {
        *self == Self::default()
    }

    /// The same, seen from the other shape.
    #[must_use]
    pub fn turned(&self, end: Tip) -> Self {
        Self {
            start: end,
            end: Some(self.start),
            start_words: self.end_words.clone(),
            end_words: self.start_words.clone(),
            ..self.clone()
        }
    }
}
