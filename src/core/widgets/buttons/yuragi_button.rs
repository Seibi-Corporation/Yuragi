use std::sync::Arc;

use egui::{Galley, Response, Role, Sense, StrokeKind, Ui, WidgetInfo, vec2};

use super::yuragi_button_look::{YuragiButtonLook, YuragiButtonVariant};
use crate::core::theme::{
    YuragiColors, YuragiIcon, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::brand::YuragiIconView;
use crate::core::widgets::interaction::{YuragiFocusRing, YuragiSpot, YuragiTooltip};
use crate::core::widgets::text::YuragiLabelRows;

/// A button with a word and, if it helps, an icon.
#[must_use]
pub struct YuragiButton<'a> {
    label: &'a str,
    variant: YuragiButtonVariant,
    icon: Option<YuragiIcon>,
    enabled: bool,
    margin: f32,
    selected: Option<bool>,
}

impl<'a> YuragiButton<'a> {
    pub const fn new(label: &'a str, variant: YuragiButtonVariant) -> Self {
        Self {
            label,
            variant,
            icon: None,
            enabled: true,
            margin: YuragiSpacing::GAP_16,
            selected: None,
        }
    }

    pub const fn icon(mut self, icon: YuragiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Less room on the sides, for a toolbar.
    pub const fn compact(mut self) -> Self {
        self.margin = YuragiSpacing::GAP_8;
        self
    }

    /// For one of several, as a tab.
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// How wide it will be.
    #[must_use]
    pub fn width(&self, ui: &Ui) -> f32 {
        self.icon_width() + self.lay_out(ui).size().x + 2.0 * self.margin
    }

    fn icon_width(&self) -> f32 {
        self.icon.map_or(0.0, |_| YuragiSizes::ICON + YuragiSpacing::GAP_8)
    }

    fn lay_out(&self, ui: &Ui) -> Arc<Galley> {
        let color = YuragiColors::of(ui.ctx()).text;
        let font = YuragiTypography::LABEL.font();
        // In some languages a name is longer than its panel, and it would push
        // everything out. In a column there is room to go on below.
        let rows = if ui.layout().is_vertical() { YuragiLabelRows::MOST } else { 1 };
        let room = ui.available_width() - self.icon_width() - 2.0 * self.margin;
        let room = room.max(YuragiSizes::CONTROL);
        ui.painter().layout_job(YuragiLabelRows::within(self.label, font, color, room, rows))
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let enabled = self.enabled && ui.is_enabled();
        let colors = YuragiColors::of(ui.ctx());
        let galley = self.lay_out(ui);
        let icon_width = self.icon_width();
        let size = vec2(self.width(ui), YuragiLabelRows::height(&galley));
        let (rect, response) =
            ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
        response.widget_info(|| WidgetInfo {
            selected: self.selected,
            ..WidgetInfo::labeled(Role::Button, enabled, self.label)
        });

        let look = YuragiButtonLook::new(self.variant, &colors, &response, enabled);
        ui.painter().rect(rect, YuragiRadius::CONTROL, look.fill, look.border, StrokeKind::Inside);
        let start = rect.left_center() + vec2(self.margin, 0.0);
        if let Some(icon) = self.icon {
            let square = vec2(YuragiSizes::ICON, YuragiSizes::ICON);
            let place = egui::Align2::LEFT_CENTER.anchor_size(start, square);
            YuragiIconView::paint(ui.painter(), icon, place, look.text);
        }
        let text = start + vec2(icon_width, -galley.size().y / 2.0);
        let is_cut = galley.elided;
        ui.painter().galley_with_override_text_color(text, galley, look.text);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
        YuragiSpot::tell(ui, self.label, rect);
        if is_cut { YuragiTooltip::show(response, self.label) } else { response }
    }
}
