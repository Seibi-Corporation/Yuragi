/// The name of every file and folder the app writes.
pub struct FileNames;

impl FileNames {
    pub const FOLDER: &'static str = "yuragi";
    pub const SETTINGS: &'static str = "settings.json";
    pub const DESK: &'static str = "desk.json";
    /// The ending of a diagram, without the dot.
    pub const DIAGRAM: &'static str = "yuragi";
    /// The ones of draw.io, which can also be opened.
    pub const OTHERS: [&'static str; 4] = [Self::DIAGRAM, "drawio", "dio", "xml"];
    /// The one of widgets to share.
    pub const LIBRARY: &'static str = "yuragilib";
    pub const PICTURES: [&'static str; 7] = ["png", "jpg", "jpeg", "webp", "gif", "bmp", "svg"];
    pub const SOUNDS: [&'static str; 6] = ["mp3", "wav", "ogg", "flac", "m4a", "aac"];
    /// A pack of textures, or a game that has them inside.
    pub const TEXTURES: [&'static str; 3] = ["zip", "mcpack", "jar"];
    /// The folder of the ones that a person uses.
    pub const TEXTURES_FOLDER: &'static str = "textures";
    /// A pack of logos, and the file where the app keeps them.
    pub const LOGOS: &'static str = "zip";
    pub const LOGOS_KEPT: &'static str = "logos.json";
    /// What a diagram takes its values from.
    pub const TABLES: [&'static str; 5] = ["xlsx", "xlsm", "csv", "tsv", "txt"];
    pub const VIDEO: &'static str = "mp4";
    pub const PNG: &'static str = "png";
    pub const SVG: &'static str = "svg";
    pub const PDF: &'static str = "pdf";
    pub const GIF: &'static str = "gif";
    pub const WEB: &'static str = "html";
    /// The one of a file that is not complete yet.
    pub const UNDONE: &'static str = "part";
    /// The first tag in the code of a drawing.
    pub const SVG_TAG: &'static str = "svg";
    /// What a person saved to use again.
    pub const WIDGETS: &'static str = "widgets.json";
    /// The work that was not saved when the app closed by surprise.
    pub const DRAFT: &'static str = "draft.json";
    /// What went wrong, to send it to who makes the app.
    pub const CRASHES: &'static str = "errors.txt";
    pub const UPDATES: &'static str = "updates";
    /// When to speak of a new version again.
    pub const REMINDER: &'static str = "reminder.json";
    pub const INSTALLER: &'static str = "yuragi_instalador.exe";
    /// What the installer leaves beside the app.
    pub const UNINSTALLER: &'static str = "unins000.exe";
    /// It asks nothing, and opens the app at the end. Each goes after a `/`.
    pub const INSTALLER_WORDS: [&'static str; 4] =
        ["silent", "norestart", "closeapplications", "opens"];
    /// The folder with how each file was before.
    pub const VERSIONS: &'static str = "versions";
    /// Where the last diagrams are.
    pub const RECENTS: &'static str = "recents.json";
}
