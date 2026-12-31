use egui::{Context, Frame, Id, Modal, Stroke};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::buttons::{YuragiButton, YuragiButtonVariant};
use crate::core::widgets::text::YuragiText;

/// What a person answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YuragiDialogAnswer {
    /// The main button.
    Accept,
    /// The other way to go on.
    Decline,
    /// Leave everything as it is: the third button, or Escape.
    Cancel,
}

/// A question that has to be answered before going on.
#[must_use]
pub struct YuragiDialog<'a> {
    pub title: &'a str,
    pub message: &'a str,
    pub accept: &'a str,
    pub decline: &'a str,
    pub cancel: &'a str,
}

impl YuragiDialog<'_> {
    pub fn show(self, ctx: &Context) -> Option<YuragiDialogAnswer> {
        let colors = YuragiColors::of(ctx);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.border))
            .corner_radius(YuragiRadius::PANEL)
            .inner_margin(YuragiSpacing::GAP_24);
        let modal = Modal::new(Id::unique("yuragi_dialog")).frame(frame).show(ctx, |ui| {
            ui.set_width(YuragiSizes::DIALOG);
            YuragiText::new(self.title, YuragiTypography::TITLE_2).show(ui);
            YuragiText::body(self.message).color(colors.muted).show(ui);
            ui.add_space(YuragiSpacing::GAP_16);
            let mut answer = None;
            ui.horizontal_wrapped(|ui| {
                for (label, variant, value) in [
                    (self.accept, YuragiButtonVariant::Primary, YuragiDialogAnswer::Accept),
                    (self.decline, YuragiButtonVariant::Secondary, YuragiDialogAnswer::Decline),
                    (self.cancel, YuragiButtonVariant::Text, YuragiDialogAnswer::Cancel),
                ] {
                    let button = YuragiButton::new(label, variant).show(ui);
                    if button.clicked() {
                        answer = Some(value);
                    }
                    // The keyboard starts on the main button.
                    let nothing = ui.memory(|memory| memory.focused().is_none());
                    if nothing && value == YuragiDialogAnswer::Accept {
                        button.request_focus();
                    }
                }
            });
            answer
        });
        let closes = modal.should_close();
        modal.inner.or_else(|| closes.then_some(YuragiDialogAnswer::Cancel))
    }
}
