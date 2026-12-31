use egui::{Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo};

use super::YuragiChoice;
use crate::core::theme::{
    YuragiBorders, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSwatch, YuragiTheme,
    YuragiTypography,
};
use crate::core::widgets::brand::YuragiIconView;
use crate::core::widgets::interaction::YuragiFocusRing;
use crate::core::widgets::text::YuragiText;

/// The colors a shape can have. The chosen one has a check.
#[must_use]
pub struct YuragiSwatchPicker<'a> {
    label: &'a str,
    choices: &'a [YuragiChoice<'a, YuragiSwatch>],
}

impl<'a> YuragiSwatchPicker<'a> {
    pub const fn new(label: &'a str, choices: &'a [YuragiChoice<'a, YuragiSwatch>]) -> Self {
        Self { label, choices }
    }

    /// The new color when the person chooses another one. `chosen` is `None`
    /// when the selected shapes have different colors.
    pub fn show(self, ui: &mut Ui, chosen: Option<YuragiSwatch>) -> Option<YuragiSwatch> {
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

fn swatch(ui: &mut Ui, choice: &YuragiChoice<'_, YuragiSwatch>, chosen: bool) -> Response {
    let size = Vec2::splat(YuragiSizes::CONTROL_SMALL);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), chosen, choice.label)
    });
    let colors = choice.value.colors(YuragiTheme::current(ui.ctx()));
    let border = Stroke::new(YuragiBorders::THICK, colors.outline);
    ui.painter().rect(rect, YuragiRadius::CONTROL, colors.fill, border, StrokeKind::Inside);
    if chosen {
        let place = Rect::from_center_size(rect.center(), Vec2::splat(YuragiSizes::ICON));
        YuragiIconView::paint(ui.painter(), YuragiIcons::CHECK, place, colors.text);
    }
    YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    response.on_hover_text(choice.label)
}
