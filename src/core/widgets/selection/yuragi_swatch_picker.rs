use egui::{Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo};

use crate::core::theme::{
    YuragiBorders, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSwatchColors, YuragiTypography,
};
use crate::core::widgets::brand::YuragiIconView;
use crate::core::widgets::interaction::{YuragiFocusRing, YuragiSpot, YuragiTooltip};
use crate::core::widgets::text::YuragiText;

/// A color to choose, and how it looks.
#[derive(Debug, Clone, Copy)]
pub struct YuragiSwatchChoice<'a, T> {
    pub value: T,
    pub label: &'a str,
    pub colors: YuragiSwatchColors,
}

/// A few colors, all in view. The chosen one has a check.
#[must_use]
pub struct YuragiSwatchPicker<'a, T> {
    label: &'a str,
    choices: &'a [YuragiSwatchChoice<'a, T>],
}

impl<'a, T: Copy + PartialEq> YuragiSwatchPicker<'a, T> {
    pub const fn new(label: &'a str, choices: &'a [YuragiSwatchChoice<'a, T>]) -> Self {
        Self { label, choices }
    }

    /// The new color when the person chooses another one. `chosen` is `None`
    /// when there is no single answer.
    pub fn show(self, ui: &mut Ui, chosen: Option<T>) -> Option<T> {
        let mut picked = None;
        ui.vertical(|ui| {
            YuragiText::new(self.label, YuragiTypography::LABEL).show(ui);
            ui.spacing_mut().interact_size.y = YuragiSizes::CONTROL_SMALL;
            ui.horizontal_wrapped(|ui| {
                for choice in self.choices {
                    let is_chosen = Some(choice.value) == chosen;
                    if swatch(ui, choice, is_chosen).clicked() && !is_chosen {
                        picked = Some(choice.value);
                    }
                }
            });
        });
        picked
    }
}

fn swatch<T>(ui: &mut Ui, choice: &YuragiSwatchChoice<'_, T>, chosen: bool) -> Response {
    let size = Vec2::splat(YuragiSizes::CONTROL_SMALL);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), chosen, choice.label)
    });
    let colors = choice.colors;
    let border = Stroke::new(YuragiBorders::THICK, colors.outline);
    ui.painter().rect(rect, YuragiRadius::CONTROL, colors.fill, border, StrokeKind::Inside);
    if chosen {
        let place = Rect::from_center_size(rect.center(), Vec2::splat(YuragiSizes::ICON));
        YuragiIconView::paint(ui.painter(), YuragiIcons::CHECK, place, colors.text);
    }
    YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    YuragiSpot::tell(ui, choice.label, rect);
    YuragiTooltip::show(response, choice.label)
}
