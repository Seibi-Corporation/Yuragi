/// The name of every file and folder the app writes.
pub struct FileNames;

impl FileNames {
    pub const FOLDER: &'static str = "yuragi";
    pub const SETTINGS: &'static str = "settings.json";
    /// The ending of a diagram, without the dot.
    pub const DIAGRAM: &'static str = "yuragi";
    /// What a person saved to use again.
    pub const WIDGETS: &'static str = "widgets.json";
    /// The work that was not saved when the app closed by surprise.
    pub const DRAFT: &'static str = "draft.json";
}
