//! The logo files and which one each theme uses.

use super::YuragiTheme;

/// A logo picture and its proportions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YuragiLogoFile {
    pub name: &'static str,
    pub png: &'static [u8],
}

/// The approved versions of the logo.
pub struct YuragiBrand;

impl YuragiBrand {
    /// The title of the window: the open file first, as it is cut on the right.
    #[must_use]
    pub fn window_title(file: Option<&str>) -> String {
        file.map_or_else(|| Self::NAME.to_owned(), |file| format!("{file} - {}", Self::NAME))
    }

    pub const NAME: &'static str = "Yuragi";
    pub const VERSION: &'static str = env!("CARGO_PKG_VERSION");
    /// The name with its version: each part of the app has the same number.
    pub const FULL_NAME: &'static str = concat!("Yuragi ", env!("CARGO_PKG_VERSION"));
    /// Identifies the app to the operating system.
    pub const APP_ID: &'static str = "yuragi";
    pub const WINDOW_ICON: &'static [u8] = include_bytes!("../../../assets/launcher/icon.png");

    const HORIZONTAL_FULL_COLOR: YuragiLogoFile = YuragiLogoFile {
        name: "horizontal_full_color",
        png: include_bytes!("../../../assets/brand/horizontal_full_color.png"),
    };
    const HORIZONTAL_ON_INK: YuragiLogoFile = YuragiLogoFile {
        name: "horizontal_on_ink",
        png: include_bytes!("../../../assets/brand/horizontal_on_ink.png"),
    };
    const SYMBOL_FULL_COLOR: YuragiLogoFile = YuragiLogoFile {
        name: "symbol_full_color",
        png: include_bytes!("../../../assets/brand/symbol_full_color.png"),
    };
    const SYMBOL_ON_INK: YuragiLogoFile = YuragiLogoFile {
        name: "symbol_on_ink",
        png: include_bytes!("../../../assets/brand/symbol_on_ink.png"),
    };

    #[must_use]
    pub const fn horizontal(theme: YuragiTheme) -> YuragiLogoFile {
        match theme {
            YuragiTheme::Dark => Self::HORIZONTAL_ON_INK,
            _ => Self::HORIZONTAL_FULL_COLOR,
        }
    }

    #[must_use]
    pub const fn symbol(theme: YuragiTheme) -> YuragiLogoFile {
        match theme {
            YuragiTheme::Dark => Self::SYMBOL_ON_INK,
            _ => Self::SYMBOL_FULL_COLOR,
        }
    }
}
