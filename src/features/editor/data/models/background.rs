use serde::{Deserialize, Serialize};

use crate::core::theme::YuragiBackdrop;

/// What repeats on the background, to draw in line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pattern {
    #[default]
    Dots,
    Lines,
    Plain,
}

/// What is behind a diagram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Background {
    pub color: YuragiBackdrop,
    pub pattern: Pattern,
}
