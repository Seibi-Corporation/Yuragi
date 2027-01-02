use egui::{Frame, Sense, Stroke, Ui, vec2};

use super::YuragiToastEnd;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcon, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTint,
};
use crate::core::widgets::brand::YuragiIconView;
use crate::core::widgets::buttons::{YuragiButton, YuragiButtonVariant};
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
        self.paint(ui, None, None);
    }

    /// With a button to hide it, and maybe another to do something about it.
    pub(super) fn show_closable(
        self,
        ui: &mut Ui,
        close: &str,
        action: Option<&str>,
    ) -> Option<YuragiToastEnd> {
        self.paint(ui, Some(close), action)
    }

    fn paint(
        self,
        ui: &mut Ui,
        close: Option<&str>,
        action: Option<&str>,
    ) -> Option<YuragiToastEnd> {
        let tint = self.tone.tint(&YuragiColors::of(ui.ctx()));
        Frame::new()
            .fill(tint.fill)
            .stroke(Stroke::new(YuragiBorders::THIN, tint.text))
            .corner_radius(YuragiRadius::CONTROL)
            .inner_margin(YuragiSpacing::GAP_12)
            .show(ui, |ui| {
                let row = |ui: &mut Ui| {
                    let square = vec2(YuragiSizes::ICON, YuragiSizes::ICON);
                    let (place, _) = ui.allocate_exact_size(square, Sense::hover());
                    YuragiIconView::paint(ui.painter(), self.tone.icon(), place, tint.text);
                    // In a column, or the words would leave instead of wrapping.
                    ui.vertical(|ui| YuragiText::body(self.message).color(tint.text).show(ui));
                };
                let Some(close) = close else {
                    ui.horizontal_top(row);
                    return None;
                };
                ui.horizontal_top(|ui| {
                    // The message wraps in the room that the buttons leave.
                    let mut room = secondary(close).width(ui) + YuragiSpacing::GAP_16;
                    if let Some(action) = action {
                        room += secondary(action).width(ui) + YuragiSpacing::GAP_8;
                    }
                    ui.vertical(|ui| {
                        // In line with the word of the button.
                        ui.add_space(YuragiSpacing::GAP_8);
                        ui.set_max_width((ui.available_width() - room).max(YuragiSizes::CONTROL));
                        ui.horizontal_top(row);
                    });
                    let acted = action.is_some_and(|action| secondary(action).show(ui).clicked());
                    let closed = secondary(close).show(ui).clicked();
                    let acted = acted.then_some(YuragiToastEnd::Acted);
                    acted.or(closed.then_some(YuragiToastEnd::Closed))
                })
                .inner
            })
            .inner
    }
}

const fn secondary(label: &str) -> YuragiButton<'_> {
    YuragiButton::new(label, YuragiButtonVariant::Secondary)
}
