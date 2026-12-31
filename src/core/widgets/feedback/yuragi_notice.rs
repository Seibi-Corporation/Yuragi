use egui::{Frame, Sense, Stroke, Ui, vec2};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcon, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTint,
};
use crate::core::widgets::brand::YuragiIconView;
use crate::core::widgets::text::YuragiText;

/// What a message means. Each tone has its own icon, never only a color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YuragiTone {
    Info,
    Success,
    Warning,
    Error,
}

impl YuragiTone {
    #[must_use]
    pub const fn icon(self) -> YuragiIcon {
        match self {
            Self::Info => YuragiIcons::INFO,
            Self::Success => YuragiIcons::SUCCESS,
            Self::Warning => YuragiIcons::WARNING,
            Self::Error => YuragiIcons::ERROR,
        }
    }

    const fn tint(self, colors: &YuragiColors) -> YuragiTint {
        match self {
            Self::Info => colors.info,
            Self::Success => colors.success,
            Self::Warning => colors.warning,
            Self::Error => colors.error,
        }
    }
}

/// A message that stays inside a screen.
#[must_use]
pub struct YuragiNotice<'a> {
    message: &'a str,
    tone: YuragiTone,
}

impl<'a> YuragiNotice<'a> {
    pub const fn new(message: &'a str, tone: YuragiTone) -> Self {
        Self { message, tone }
    }

    pub fn show(self, ui: &mut Ui) {
        let tint = self.tone.tint(&YuragiColors::of(ui.ctx()));
        Frame::new()
            .fill(tint.fill)
            .stroke(Stroke::new(YuragiBorders::THIN, tint.text))
            .corner_radius(YuragiRadius::CONTROL)
            .inner_margin(YuragiSpacing::GAP_12)
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let square = vec2(YuragiSizes::ICON, YuragiSizes::ICON);
                    let (place, _) = ui.allocate_exact_size(square, Sense::hover());
                    YuragiIconView::paint(ui.painter(), self.tone.icon(), place, tint.text);
                    YuragiText::body(self.message).color(tint.text).show(ui);
                });
            });
    }
}
