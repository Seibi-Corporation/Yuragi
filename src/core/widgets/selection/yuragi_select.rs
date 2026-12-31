use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Align2, Color32, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};

use super::YuragiChoice;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcon, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::brand::YuragiIconView;
use crate::core::widgets::buttons::YuragiIconButton;
use crate::core::widgets::interaction::YuragiFocusRing;
use crate::core::widgets::menus::YuragiMenu;
use crate::core::widgets::text::YuragiText;

/// One option of a long list, which opens under its field.
#[must_use]
pub struct YuragiSelect<'a, T> {
    label: &'a str,
    choices: &'a [YuragiChoice<'a, T>],
}

impl<'a, T: Copy + PartialEq> YuragiSelect<'a, T> {
    pub const fn new(label: &'a str, choices: &'a [YuragiChoice<'a, T>]) -> Self {
        Self { label, choices }
    }

    /// The new value when the person chooses another one.
    pub fn show(self, ui: &mut Ui, chosen: T) -> Option<T> {
        let colors = YuragiColors::of(ui.ctx());
        let mut picked = None;
        ui.vertical(|ui| {
            YuragiText::new(self.label, YuragiTypography::CAPTION).color(colors.muted).show(ui);
            let current = self.choices.iter().find(|choice| choice.value == chosen);
            let words = current.map(|choice| choice.label).unwrap_or_default();
            let field = row(ui, words, Some(YuragiIcons::EXPAND), Look::Field);
            field.widget_info(|| {
                let mut info = WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), self.label);
                info.current_text_value = Some(words.to_owned());
                info
            });
            YuragiMenu::show_wide(&field, YuragiSizes::SELECT_MENU, |ui| {
                picked = options(ui, &field, self.choices, chosen);
            });
        });
        picked
    }
}

/// The options of an open menu. Choosing one closes it.
fn options<T: Copy + PartialEq>(
    ui: &mut Ui,
    button: &Response,
    choices: &[YuragiChoice<'_, T>],
    chosen: T,
) -> Option<T> {
    let mut picked = None;
    ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
    for choice in choices {
        let is_chosen = choice.value == chosen;
        let mark = is_chosen.then_some(YuragiIcons::CHECK);
        let option = row(ui, choice.label, mark, Look::Option);
        option
            .widget_info(|| WidgetInfo::selected(Role::RadioButton, true, is_chosen, choice.label));
        if option.clicked() {
            picked = (!is_chosen).then_some(choice.value);
            YuragiMenu::close(button);
        }
    }
    picked
}

/// One option of a list, which opens from a button with only an icon.
#[must_use]
pub struct YuragiIconSelect<'a, T> {
    icon: YuragiIcon,
    label: &'a str,
    choices: &'a [YuragiChoice<'a, T>],
}

impl<'a, T: Copy + PartialEq> YuragiIconSelect<'a, T> {
    pub const fn new(icon: YuragiIcon, label: &'a str, choices: &'a [YuragiChoice<'a, T>]) -> Self {
        Self { icon, label, choices }
    }

    /// The new value when the person chooses another one.
    pub fn show(self, ui: &mut Ui, chosen: T) -> Option<T> {
        let button = YuragiIconButton::new(self.icon, self.label).outlined().show(ui);
        let mut picked = None;
        YuragiMenu::show_wide(&button, YuragiSizes::SELECT_MENU, |ui| {
            picked = options(ui, &button, self.choices, chosen);
        });
        picked
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Field,
    Option,
}

/// Words on the left, cut when they do not fit, and an icon on the right.
fn row(ui: &mut Ui, words: &str, icon: Option<YuragiIcon>, look: Look) -> Response {
    let colors = YuragiColors::of(ui.ctx());
    let size = vec2(ui.available_width(), YuragiSizes::CONTROL);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let fill = if response.is_pointer_button_down_on() {
        colors.pressed
    } else if response.hovered() {
        colors.hover
    } else if look == Look::Field {
        colors.surface
    } else {
        Color32::TRANSPARENT
    };
    let is_field = look == Look::Field;
    let border =
        if is_field { Stroke::new(YuragiBorders::THIN, colors.border) } else { Stroke::NONE };
    ui.painter().rect(rect, YuragiRadius::CONTROL, fill, border, StrokeKind::Inside);

    let inner = rect.shrink2(vec2(YuragiSpacing::GAP_8, 0.0));
    let square = vec2(YuragiSizes::ICON, YuragiSizes::ICON);
    let place: Rect = Align2::RIGHT_CENTER.anchor_size(inner.right_center(), square);
    if let Some(icon) = icon {
        YuragiIconView::paint(ui.painter(), icon, place, colors.text);
    }
    let font = YuragiTypography::BODY.font();
    let mut job = LayoutJob::simple_singleline(words.to_owned(), font, colors.text);
    job.wrap = TextWrapping::truncate_at_width(place.left() - inner.left());
    let galley = ui.painter().layout_job(job);
    let corner = inner.left_center() - vec2(0.0, galley.size().y / 2.0);
    ui.painter().galley(corner, galley, colors.text);
    YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    response
}
