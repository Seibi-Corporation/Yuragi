use egui::{Color32, Label, Response, RichText, Ui};

use crate::core::theme::{YuragiColors, YuragiTextStyle, YuragiTypography};

/// A text in one of the styles of the type scale.
#[must_use]
pub struct YuragiText<'a> {
    text: &'a str,
    style: YuragiTextStyle,
    color: Option<Color32>,
    truncated: bool,
}

impl<'a> YuragiText<'a> {
    pub const fn new(text: &'a str, style: YuragiTextStyle) -> Self {
        Self { text, style, color: None, truncated: false }
    }

    pub const fn body(text: &'a str) -> Self {
        Self::new(text, YuragiTypography::BODY)
    }

    /// The main text color of the theme when it is not set.
    pub const fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// On one line, cut with dots when it does not fit.
    pub const fn truncated(mut self) -> Self {
        self.truncated = true;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let color = self.color.unwrap_or_else(|| YuragiColors::of(ui.ctx()).text);
        let text = RichText::new(self.text)
            .font(self.style.font())
            .line_height(Some(self.style.line))
            .color(color);
        let label = Label::new(text).selectable(false);
        ui.add(if self.truncated { label.truncate() } else { label })
    }
}
