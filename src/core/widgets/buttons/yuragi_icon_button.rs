use egui::{Rect, Response, Role, Sense, StrokeKind, Ui, Vec2, WidgetInfo};

use super::yuragi_button_look::{YuragiButtonLook, YuragiButtonVariant};
use crate::core::theme::{YuragiColors, YuragiIcon, YuragiRadius, YuragiSizes};
use crate::core::widgets::brand::YuragiIconView;
use crate::core::widgets::interaction::YuragiFocusRing;

/// A button with only an icon. Its name shows when the pointer rests on it.
#[must_use]
pub struct YuragiIconButton<'a> {
    icon: YuragiIcon,
    label: &'a str,
    tip: Option<&'a str>,
    enabled: bool,
    selected: Option<bool>,
    size: f32,
}

impl<'a> YuragiIconButton<'a> {
    /// `label` is what a screen reader says.
    pub const fn new(icon: YuragiIcon, label: &'a str) -> Self {
        Self { icon, label, tip: None, enabled: true, selected: None, size: YuragiSizes::CONTROL }
    }

    /// The help when it says more than the label, as the keys.
    pub const fn tip(mut self, tip: &'a str) -> Self {
        self.tip = Some(tip);
        self
    }

    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Inside another piece.
    pub const fn small(mut self) -> Self {
        self.size = YuragiSizes::CONTROL_SMALL;
        self
    }

    /// For a button that turns something on and off.
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let enabled = self.enabled && ui.is_enabled();
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), sense);
        response.widget_info(|| WidgetInfo {
            selected: self.selected,
            ..WidgetInfo::labeled(Role::Button, enabled, self.label)
        });

        let colors = YuragiColors::of(ui.ctx());
        let is_on = self.selected == Some(true);
        let variant = if is_on { YuragiButtonVariant::Primary } else { YuragiButtonVariant::Text };
        let look = YuragiButtonLook::new(variant, &colors, &response, enabled);
        ui.painter().rect(rect, YuragiRadius::CONTROL, look.fill, look.border, StrokeKind::Inside);
        let place = Rect::from_center_size(
            rect.center(),
            Vec2::splat(self.size * YuragiSizes::ICON / YuragiSizes::CONTROL),
        );
        YuragiIconView::paint(ui.painter(), self.icon, place, look.text);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
        response.on_hover_text(self.tip.unwrap_or(self.label))
    }
}
