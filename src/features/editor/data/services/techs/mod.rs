//! The cards of technologies, and the logos that a person has for them.

mod catalog;
mod image_tracer;
mod logo_pack;

pub use catalog::{TECHS, TechEntry};
pub use image_tracer::ImageTracer;
pub use logo_pack::{Logo, LogoPack};

use crate::core::l10n::YuragiSearch;

/// The ones with those words in their name.
pub fn techs(search: &str) -> impl Iterator<Item = &'static TechEntry> {
    TECHS.iter().filter(move |(name, ..)| YuragiSearch::finds(name, search))
}
