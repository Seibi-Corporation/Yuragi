use egui::text::{LayoutJob, TextWrapping};
use egui::{Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::brand::YuragiIconView;
use crate::core::widgets::interaction::{YuragiFade, YuragiFocusRing};
use crate::core::widgets::text::YuragiText;

/// One option of a [`YuragiChoiceGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YuragiChoice<'a, T> {
    pub value: T,
    pub label: &'a str,
}

/// A few options, all in view, with one chosen. The chosen one has a check as
/// well as a color, and the options wrap when they do not fit.
#[must_use]
pub struct YuragiChoiceGroup<'a, T> {
    label: &'a str,
    choices: &'a [YuragiChoice<'a, T>],
    shows_title: bool,
}

impl<'a, T: Copy + PartialEq> YuragiChoiceGroup<'a, T> {
    pub const fn new(label: &'a str, choices: &'a [YuragiChoice<'a, T>]) -> Self {
        Self { label, choices, shows_title: true }
    }

    /// When what is around already says it.
    pub const fn without_title(mut self) -> Self {
        self.shows_title = false;
        self
    }

    /// The new value when the person chooses another one.
    pub fn show(self, ui: &mut Ui, chosen: T) -> Option<T> {
        let mut picked = None;
        ui.vertical(|ui| {
            if self.shows_title {
                YuragiText::new(self.label, YuragiTypography::LABEL).show(ui);
            }
            ui.horizontal_wrapped(|ui| {
                for choice in self.choices {
                    let is_chosen = choice.value == chosen;
                    if option(ui, choice.label, is_chosen).clicked() && !is_chosen {
                        picked = Some(choice.value);
                    }
                }
            });
        });
        picked
    }
}

fn option(ui: &mut Ui, label: &str, chosen: bool) -> Response {
    let colors = YuragiColors::of(ui.ctx());
    let text_color = if chosen { colors.primary.text } else { colors.text };
    let font = YuragiTypography::LABEL.font();
    // The room of the mark is always there, so choosing moves nothing.
    let mark = YuragiSizes::ICON + YuragiSpacing::GAP_4;
    let mut words = LayoutJob::simple_singleline(label.to_owned(), font, text_color);
    let room = ui.available_width() - mark - 2.0 * YuragiSpacing::GAP_12;
    words.wrap = TextWrapping::truncate_at_width(room.max(YuragiSizes::CONTROL));
    let galley = ui.painter().layout_job(words);
    let width = mark + galley.size().x + 2.0 * YuragiSpacing::GAP_12;
    let (rect, response) =
        ui.allocate_exact_size(vec2(width, YuragiSizes::CONTROL), Sense::click());
    response
        .widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), chosen, label));

    let there = YuragiFade::part(&response, "chosen", chosen);
    let rest = YuragiFade::color(&response, colors.surface, colors.hover, colors.pressed);
    let primary = colors.primary;
    let full = YuragiFade::color(&response, primary.rest, primary.hover, primary.pressed);
    let fill = rest.lerp_to_gamma(full, there);
    let border = Stroke::new(YuragiBorders::THIN, if chosen { fill } else { colors.border });
    ui.painter().rect(rect, YuragiRadius::CONTROL, fill, border, StrokeKind::Inside);
    let start = rect.left_center() + vec2(YuragiSpacing::GAP_12, 0.0);
    // The words leave the middle when the mark comes.
    let aside = egui::lerp(0.5..=1.0, there) * mark;
    let words = start + vec2(aside, -galley.size().y / 2.0);
    if chosen {
        let square = vec2(YuragiSizes::ICON, YuragiSizes::ICON);
        let place = egui::Align2::LEFT_CENTER.anchor_size(start, square);
        YuragiIconView::paint(
            ui.painter(),
            YuragiIcons::CHECK,
            place,
            text_color.gamma_multiply(there),
        );
    }
    ui.painter().galley(words, galley, text_color);
    YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    response
}
