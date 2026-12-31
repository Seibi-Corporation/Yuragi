use egui::{Context, Ui};

use super::YuragiModal;
use crate::core::theme::{YuragiColors, YuragiSizes, YuragiTypography};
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
        let muted = YuragiColors::of(ctx).muted;
        let message = |ui: &mut Ui| {
            YuragiText::new(self.title, YuragiTypography::TITLE_2).show(ui);
            YuragiText::body(self.message).color(muted).show(ui);
        };
        let (answer, left) = YuragiModal::show(ctx, YuragiSizes::DIALOG, message, |ui| {
            let mut answer = None;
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
            answer
        });
        answer.or_else(|| left.then_some(YuragiDialogAnswer::Cancel))
    }
}
