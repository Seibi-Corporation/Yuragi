//! A place of the internet, from what a person writes.

use super::{BlockKind, Diagram, Event, ObjectId, PageWay, Shape};

/// The only ones that a diagram opens. A file can come from anywhere, and
/// another kind of address could start a program.
const KINDS: [&str; 3] = ["https://", "http://", "mailto:"];

impl Shape {
    pub const LONGEST_WEB: usize = 2000;

    /// The address that it opens, if what it says is one.
    #[must_use]
    pub fn address(&self) -> Option<String> {
        let text = self.web.trim();
        if text.is_empty() || text.contains(|one: char| one.is_whitespace() || one.is_control()) {
            return None;
        }
        let lower = text.to_lowercase();
        if KINDS.iter().any(|kind| lower.starts_with(kind) && text.len() > kind.len()) {
            return Some(text.to_owned());
        }
        // As people write them, without the kind.
        let is_bare = text.contains('.') && !text.contains(':') && !text.starts_with(['.', '/']);
        is_bare.then(|| [KINDS[0], text].concat())
    }
}

impl Diagram {
    /// What others see: without what is only for who draws.
    #[must_use]
    pub fn shared(&self) -> Self {
        let own: Vec<_> =
            self.shapes().iter().filter(|shape| shape.is_private).map(|shape| shape.id).collect();
        let mut shared = Self { source: None, ..self.clone() };
        if !own.is_empty() {
            shared.remove(&own);
        }
        shared
    }

    /// Where an object goes when it is pressed, if that is all it does, and the
    /// script that says it.
    #[must_use]
    pub fn link_of(&self, id: ObjectId) -> Option<(ObjectId, PageWay)> {
        let scripts = self.scripts_of(id).filter(|script| script.when == Event::Pressed);
        scripts.into_iter().find_map(|script| match script.blocks.as_slice() {
            [one] => match one.kind {
                BlockKind::Turn { to } => Some((script.id, to)),
                _ => None,
            },
            _ => None,
        })
    }
}
