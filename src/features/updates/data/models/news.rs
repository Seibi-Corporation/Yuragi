use serde::{Deserialize, Serialize};

/// What the page of the app says of its last version.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct News {
    pub version: String,
    /// The fingerprint of the installer: what comes has to have the same one.
    pub sha256: String,
}

/// What whoever makes the app wants of an old version. It is a file apart, to
/// change it at any time without another version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    /// The old one cannot be used until it is updated.
    pub mandatory: bool,
}
