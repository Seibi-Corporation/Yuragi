use super::super::super::data::models::ObjectId;

/// The text of a shape while a person writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextDraft {
    pub id: ObjectId,
    pub text: String,
    /// The field still has to take the keyboard.
    pub is_new: bool,
}
