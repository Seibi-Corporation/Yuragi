/// The places of the internet where the app goes: to see if there is a new
/// version, and the rest only when it is asked.
pub struct WebPlaces;

impl WebPlaces {
    /// Where the last version can be brought by hand.
    pub const LAST: &'static str = "https://github.com/Seibi-Corporation/Yuragi/releases/latest";
    /// What the last version is. The CI writes it.
    pub const NEWS: &'static str =
        "https://github.com/Seibi-Corporation/Yuragi/releases/latest/download/news.json";
    pub const INSTALLER: &'static str =
        "https://github.com/Seibi-Corporation/Yuragi/releases/latest/download/yuragi_installer.exe";
    /// If it is mandatory. It is a file of the main branch, to change it by hand.
    pub const RULE: &'static str =
        "https://raw.githubusercontent.com/Seibi-Corporation/Yuragi/main/updates.json";
    /// Simple Icons: an open library of logos. It is not of the app, and what it
    /// brings stays in the computer of the person.
    pub const LOGOS: &'static str =
        "https://github.com/simple-icons/simple-icons/archive/refs/tags/16.42.0.zip";
}
