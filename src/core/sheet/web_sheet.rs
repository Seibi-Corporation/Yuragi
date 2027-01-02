use std::fmt::Write as _;

use egui::Color32;

use super::SvgSheet;
use crate::core::theme::{YuragiColors, YuragiWeight};

/// How every page of the internet looks, and what makes it answer.
const LOOK: &str = include_str!("../../../assets/web/page.css");
const PLAYER: &str = include_str!("../../../assets/web/player.js");

/// A page of the internet that needs nothing from outside.
pub struct WebSheet<'a> {
    pub name: &'a str,
    pub language: &'a str,
    pub colors: YuragiColors,
    /// What its player knows, in JSON.
    pub book: &'a str,
}

impl WebSheet<'_> {
    #[must_use]
    pub fn color(color: Color32) -> String {
        let [red, green, blue, _] = color.to_srgba_unmultiplied();
        format!("#{red:02x}{green:02x}{blue:02x}")
    }

    #[must_use]
    pub fn write(&self) -> String {
        let Self { name, language, colors, book } = self;
        let name = name.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        // The ones of the code and of a hand only go when there is some.
        let is_used = |one: &YuragiWeight| {
            let is_other = matches!(one, YuragiWeight::Code | YuragiWeight::Hand);
            !is_other || book.contains(one.family_name())
        };
        let fonts = SvgSheet::fonts(YuragiWeight::ALL.into_iter().filter(is_used));
        let mut page = String::new();
        let _ = write!(
            page,
            "<!doctype html>\n<html lang=\"{language}\">\n<head>\n<meta charset=\"utf-8\">\n\
             <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
             <title>{name}</title>\n<style>\n{fonts}:root {{",
        );
        for (role, color) in [
            ("background", colors.background),
            ("surface", colors.surface),
            ("text", colors.text),
            ("border", colors.border),
            ("hover", colors.hover),
            ("primary", colors.primary.rest),
            ("on-primary", colors.primary.text),
            ("focus", colors.focus_ring),
        ] {
            let _ = write!(page, " --{role}: {};", Self::color(color));
        }
        // Nothing of what a person wrote can close the script.
        let book = book.replace('<', "\\u003c");
        let _ = write!(
            page,
            " }}\n{LOOK}</style>\n</head>\n<body>\n<main></main>\n<nav></nav>\n\
             <script type=\"application/json\" id=\"diagram\">{book}</script>\n\
             <script>\n{PLAYER}</script>\n</body>\n</html>\n",
        );
        page
    }
}
