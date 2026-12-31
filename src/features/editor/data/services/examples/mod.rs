//! Widgets ready to use, to open and to change. One in each file.

mod lever;
mod making;

use super::super::models::{Diagram, Widget};
use crate::core::l10n::YuragiTexts;

/// The widgets of example that come with the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Example {
    Lever,
}

impl Example {
    pub const ALL: [Self; 1] = [Self::Lever];

    #[must_use]
    pub const fn name(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Lever => texts.library_lever,
        }
    }

    #[must_use]
    pub fn content(self) -> Diagram {
        match self {
            Self::Lever => lever::draw(),
        }
    }

    #[must_use]
    pub fn widget(self, texts: &YuragiTexts) -> Widget {
        let (name, group) = (self.name(texts).to_owned(), texts.library_examples.to_owned());
        Widget { name, group, content: self.content() }
    }
}
