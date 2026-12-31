use super::Diagram;

/// Something a person drew once and uses again in any diagram.
#[derive(Debug, Clone, PartialEq)]
pub struct Widget {
    pub name: String,
    /// Where the person keeps it, or nothing.
    pub group: String,
    pub content: Diagram,
}

impl Widget {
    /// Something in it moves by itself or can be used.
    #[must_use]
    pub fn is_alive(&self) -> bool {
        !self.content.scripts().is_empty()
            || self
                .content
                .shapes()
                .iter()
                .any(|shape| shape.entrance.is_some() || shape.kind.has_level())
    }
}
