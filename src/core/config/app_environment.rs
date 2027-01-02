/// Who the app is for: the person who builds it, or everybody.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEnvironment {
    /// Has the gallery of pieces.
    Dev,
    Prod,
}

impl AppEnvironment {
    /// Dev in a debug build, prod in a release one.
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(debug_assertions) { Self::Dev } else { Self::Prod }
    }

    /// Who builds it always has the last one.
    #[must_use]
    pub const fn has_updates(self) -> bool {
        matches!(self, Self::Prod)
    }

    #[must_use]
    pub const fn has_gallery(self) -> bool {
        matches!(self, Self::Dev)
    }
}
