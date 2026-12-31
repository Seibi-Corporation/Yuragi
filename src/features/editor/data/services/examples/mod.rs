//! Widgets ready to use, to open and to change. One in each file.

mod computing;
mod energy;
mod lever;
mod making;

use super::super::models::{Diagram, Widget};
use crate::core::l10n::YuragiTexts;

/// The widgets of example that come with the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Example {
    Lever,
    Door,
    Clock,
    Music,
    Blast,
    Race,
    Steps,
}

impl Example {
    pub const ALL: [Self; 7] =
        [Self::Lever, Self::Door, Self::Clock, Self::Music, Self::Blast, Self::Race, Self::Steps];

    #[must_use]
    pub const fn name(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Lever => texts.library_lever,
            Self::Door => texts.cubes_machine_door,
            Self::Clock => texts.cubes_machine_clock,
            Self::Music => texts.cubes_machine_music,
            Self::Blast => texts.cubes_machine_blast,
            Self::Race => texts.stories_race,
            Self::Steps => texts.stories_steps,
        }
    }

    #[must_use]
    pub fn content(self, texts: &YuragiTexts) -> Diagram {
        match self {
            Self::Lever => lever::draw(),
            Self::Door => energy::door(),
            Self::Clock => energy::clock(),
            Self::Music => energy::music(),
            Self::Blast => energy::blast(),
            Self::Race => computing::race(texts.stories_race_start),
            Self::Steps => computing::slider(texts.stories_steps_slide),
        }
    }

    #[must_use]
    pub fn widget(self, texts: &YuragiTexts) -> Widget {
        let group = match self {
            Self::Lever => texts.library_examples,
            Self::Race | Self::Steps => texts.stories_panel,
            _ => texts.cubes_panel,
        };
        let (name, group) = (self.name(texts).to_owned(), group.to_owned());
        Widget { name, group, content: self.content(texts) }
    }
}
