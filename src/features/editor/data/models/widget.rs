use super::Diagram;

/// Something a person drew once and uses again in any diagram.
#[derive(Debug, Clone, PartialEq)]
pub struct Widget {
    pub name: String,
    pub content: Diagram,
}
