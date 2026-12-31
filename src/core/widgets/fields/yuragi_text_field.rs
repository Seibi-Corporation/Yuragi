use egui::{Margin, Response, Stroke, TextEdit, Ui, vec2};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::interaction::YuragiFocusRing;
use crate::core::widgets::text::YuragiText;

/// A line of text with its name above.
#[must_use]
pub struct YuragiTextField<'a> {
    label: &'a str,
    rows: usize,
}

impl<'a> YuragiTextField<'a> {
    pub const fn new(label: &'a str) -> Self {
        Self { label, rows: 1 }
    }

    /// Several lines, this many in view.
    pub const fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    pub fn show(self, ui: &mut Ui, text: &mut String) -> Response {
        let colors = YuragiColors::of(ui.ctx());
        ui.vertical(|ui| {
            YuragiText::new(self.label, YuragiTypography::CAPTION).color(colors.muted).show(ui);
            let outline = Stroke::new(YuragiBorders::THIN, colors.border);
            let visuals = ui.visuals_mut();
            // The ring says where the keyboard is, as in every other piece.
            visuals.selection.stroke = outline;
            let widgets = &mut visuals.widgets;
            for state in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active] {
                state.bg_stroke = outline;
                state.corner_radius = YuragiRadius::CONTROL.into();
                state.expansion = 0.0;
            }
            let more = self.rows.saturating_sub(1);
            let more: f32 = (0..more).map(|_| YuragiTypography::BODY.line).sum();
            let size = vec2(ui.available_width(), YuragiSizes::CONTROL + more);
            let above = (YuragiSizes::CONTROL - YuragiTypography::BODY.line) / 2.0;
            let field = if self.rows > 1 {
                TextEdit::multiline(text).desired_rows(self.rows)
            } else {
                TextEdit::singleline(text)
            };
            let field = field
                .margin(Margin::from(vec2(YuragiSpacing::GAP_12, above)))
                .text_color(colors.text)
                .desired_width(size.x);
            let response = ui.add_sized(size, field);
            ui.ctx().accesskit_node_builder(response.id, |node| node.set_label(self.label));
            YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
            response
        })
        .inner
    }
}
