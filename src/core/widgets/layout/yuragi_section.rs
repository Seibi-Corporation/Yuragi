use egui::{Frame, Stroke, Ui};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::text::YuragiText;

/// A group of a screen: a title over a panel.
pub struct YuragiSection;

impl YuragiSection {
    pub fn show<R>(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
        let colors = YuragiColors::of(ui.ctx());
        YuragiText::new(title, YuragiTypography::TITLE_2).show(ui);
        let inner = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.divider))
            .corner_radius(YuragiRadius::PANEL)
            .inner_margin(YuragiSpacing::GAP_16)
            .show(ui, |ui| {
                ui.take_available_width();
                content(ui)
            })
            .inner;
        ui.add_space(YuragiSpacing::GAP_24);
        inner
    }
}
