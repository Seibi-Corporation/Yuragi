use egui::{DragValue, Response, Stroke, Ui, vec2};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiTextStyle,
    YuragiTypography,
};
use crate::core::widgets::interaction::YuragiFocusRing;
use crate::core::widgets::text::YuragiText;

/// A number with its name above. It can be typed, or dragged sideways.
#[must_use]
pub struct YuragiNumberField<'a> {
    label: &'a str,
    width: f32,
    least: f32,
    most: f32,
    decimals: usize,
}

impl<'a> YuragiNumberField<'a> {
    pub const fn new(label: &'a str, width: f32) -> Self {
        Self { label, width, least: f32::NEG_INFINITY, most: f32::INFINITY, decimals: 0 }
    }

    /// The smallest number it takes.
    pub const fn least(mut self, least: f32) -> Self {
        self.least = least;
        self
    }

    /// The largest number it takes.
    pub const fn most(mut self, most: f32) -> Self {
        self.most = most;
        self
    }

    /// With digits after the point, for seconds.
    pub const fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    pub fn show(self, ui: &mut Ui, value: &mut f32) -> Response {
        let colors = YuragiColors::of(ui.ctx());
        ui.vertical(|ui| {
            ui.set_width(self.width);
            const NAME: YuragiTextStyle = YuragiTypography::CAPTION;
            YuragiText::new(self.label, NAME).color(colors.muted).show(ui);
            let widgets = &mut ui.visuals_mut().widgets;
            for state in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active] {
                state.weak_bg_fill = colors.surface;
                state.bg_stroke = Stroke::new(YuragiBorders::THIN, colors.border);
                state.corner_radius = YuragiRadius::CONTROL.into();
                state.expansion = 0.0;
            }
            ui.visuals_mut().extreme_bg_color = colors.surface;
            ui.style_mut().drag_value_text_style = egui::TextStyle::Body;
            let size = vec2(self.width, YuragiSizes::CONTROL);
            ui.spacing_mut().interact_size = size;
            let field = DragValue::new(value)
                .range(self.least..=self.most)
                .speed(if self.decimals == 0 { 1.0 } else { YuragiMotion::SHORTEST / 2.0 })
                .max_decimals(self.decimals)
                .update_while_editing(false);
            let response = ui.add_sized(size, field);
            ui.ctx().accesskit_node_builder(response.id, |node| node.set_label(self.label));
            YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
            response
        })
        .inner
    }
}
