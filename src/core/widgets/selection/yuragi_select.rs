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
use crate::core::widgets::interaction::{YuragiFade, YuragiFocusRing, YuragiSpot, YuragiTooltip};
use crate::core::widgets::menus::YuragiMenu;
use crate::core::widgets::text::YuragiText;

/// Draws an option in its place, at the left of its words.
pub type YuragiPicture<'a, T> = &'a dyn Fn(&Ui, Rect, T);

/// One option of a long list, which opens under its field.
#[must_use]
pub struct YuragiSelect<'a, T> {
    label: &'a str,
    choices: &'a [YuragiChoice<'a, T>],
    is_inline: bool,
    picture: Option<YuragiPicture<'a, T>>,
}

impl<'a, T: Copy + PartialEq> YuragiSelect<'a, T> {
    pub const fn new(label: &'a str, choices: &'a [YuragiChoice<'a, T>]) -> Self {
        Self { label, choices, is_inline: false, picture: None }
    }

    /// Inside a sentence: only as wide as its words, and its name is heard but
    /// not seen.
    pub const fn inline(mut self) -> Self {
        self.is_inline = true;
        self
    }

    /// Each option of the open list also has a picture.
    pub const fn pictures(mut self, picture: YuragiPicture<'a, T>) -> Self {
        self.picture = Some(picture);
        self
    }

    /// The new value when the person chooses another one.
    pub fn show(self, ui: &mut Ui, chosen: T) -> Option<T> {
        let colors = YuragiColors::of(ui.ctx());
        let mut picked = None;
        let is_inline = self.is_inline;
        let mut content = |ui: &mut Ui| {
            if !is_inline {
                let label = YuragiText::new(self.label, YuragiTypography::CAPTION);
                label.color(colors.muted).show(ui);
            }
            let current = self.choices.iter().find(|choice| choice.value == chosen);
            let words = current.map(|choice| choice.label).unwrap_or_default();
            let look = if is_inline { Look::Inline } else { Look::Field };
            let field = row(ui, words, Some(YuragiIcons::EXPAND), look);
            field.widget_info(|| {
                let mut info = WidgetInfo::labeled(Role::ComboBox, ui.is_enabled(), self.label);
                info.current_text_value = Some(words.to_owned());
                info
            });
            YuragiSpot::tell(ui, self.label, field.rect);
            YuragiMenu::show_wide(&field, YuragiSizes::SELECT_MENU, |ui| {
                picked = options(ui, &field, self.choices, chosen, self.picture);
            });
        };
        // In a sentence it goes on in the same line.
        if is_inline {
            content(ui);
        } else {
            ui.vertical(content);
        }
        picked
    }
}

/// The options of an open menu. Choosing one closes it.
fn options<T: Copy + PartialEq>(
    ui: &mut Ui,
    button: &Response,
    choices: &[YuragiChoice<'_, T>],
    chosen: T,
    picture: Option<YuragiPicture<'_, T>>,
) -> Option<T> {
    let mut picked = None;
    ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
    for choice in choices {
        let is_chosen = choice.value == chosen;
        let mark = is_chosen.then_some(YuragiIcons::CHECK);
        let look = if picture.is_some() { Look::Pictured } else { Look::Option };
        let option = row(ui, choice.label, mark, look);
        if let Some(picture) = picture.filter(|_| ui.is_rect_visible(option.rect)) {
            picture(ui, picture_place(option.rect), choice.value);
        }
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
            picked = options(ui, &button, self.choices, chosen, None);
        });
        picked
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Field,
    Inline,
    Option,
    /// The same, with room for a picture.
    Pictured,
}

fn picture_place(row: Rect) -> Rect {
    let size = YuragiSizes::OPTION_PICTURE.into();
    let corner = row.left_center() + vec2(YuragiSpacing::GAP_8, 0.0);
    Align2::LEFT_CENTER.anchor_size(corner, size)
}

/// Words on the left, cut when they do not fit, and an icon on the right.
fn row(ui: &mut Ui, words: &str, icon: Option<YuragiIcon>, look: Look) -> Response {
    let colors = YuragiColors::of(ui.ctx());
    let font = YuragiTypography::BODY.font();
    let mut job = LayoutJob::simple_singleline(words.to_owned(), font, colors.text);
    let sides = 2.0 * YuragiSpacing::GAP_8 + YuragiSizes::ICON;
    let size = if look == Look::Inline {
        let own = ui.painter().layout_job(job.clone()).size().x.ceil() + sides;
        vec2(own.min(ui.max_rect().width()), YuragiSizes::CONTROL_SMALL)
    } else {
        let height = if look == Look::Pictured {
            YuragiSizes::OPTION_PICTURE[1] + YuragiSpacing::GAP_8
        } else {
            YuragiSizes::CONTROL
        };
        vec2(ui.available_width(), height)
    };
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let is_field = !matches!(look, Look::Option | Look::Pictured);
    let rest = if is_field { colors.surface } else { Color32::TRANSPARENT };
    let fill = YuragiFade::color(&response, rest, colors.hover, colors.pressed);
    let border =
        if is_field { Stroke::new(YuragiBorders::THIN, colors.border) } else { Stroke::NONE };
    ui.painter().rect(rect, YuragiRadius::CONTROL, fill, border, StrokeKind::Inside);

    let mut inner = rect.shrink2(vec2(YuragiSpacing::GAP_8, 0.0));
    let square = vec2(YuragiSizes::ICON, YuragiSizes::ICON);
    let place: Rect = Align2::RIGHT_CENTER.anchor_size(inner.right_center(), square);
    if let Some(icon) = icon {
        YuragiIconView::paint(ui.painter(), icon, place, colors.text);
    }
    if look == Look::Pictured {
        inner.min.x = picture_place(rect).right() + YuragiSpacing::GAP_12;
    }
    job.wrap = TextWrapping::truncate_at_width(place.left() - inner.left());
    let galley = ui.painter().layout_job(job);
    let is_cut = galley.elided;
    let corner = inner.left_center() - vec2(0.0, galley.size().y / 2.0);
    ui.painter().galley(corner, galley, colors.text);
    YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    if is_cut { YuragiTooltip::show(response, words) } else { response }
}
