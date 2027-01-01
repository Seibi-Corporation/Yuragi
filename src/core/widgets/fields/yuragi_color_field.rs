use egui::ecolor::{Hsva, HsvaGamma};
use egui::{Color32, Id, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};

use super::{YuragiSlider, YuragiTextField};
use crate::core::theme::{
    YuragiBorders, YuragiColorCode, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::interaction::{YuragiFocusRing, YuragiTooltip};
use crate::core::widgets::menus::YuragiMenu;
use crate::core::widgets::text::YuragiText;

/// What the parts of a color are called.
#[derive(Debug, Clone, Copy)]
pub struct YuragiColorWords<'a> {
    pub hue: &'a str,
    pub saturation: &'a str,
    pub light: &'a str,
    pub solid: &'a str,
    /// Its code, as `#d94a2b`.
    pub code: &'a str,
}

/// Any color: a button that shows it, and a menu to change it by its hue, its
/// light and how solid it is, or by its code.
#[must_use]
pub struct YuragiColorField<'a> {
    label: &'a str,
    words: YuragiColorWords<'a>,
}

impl<'a> YuragiColorField<'a> {
    pub const fn new(label: &'a str, words: YuragiColorWords<'a>) -> Self {
        Self { label, words }
    }

    /// Says if the person changed it.
    pub fn show(self, ui: &mut Ui, color: &mut [u8; 4]) -> bool {
        let was = *color;
        YuragiText::new(self.label, YuragiTypography::CAPTION)
            .color(YuragiColors::of(ui.ctx()).muted)
            .show(ui);
        let button = swatch(ui, self.label, *color);
        YuragiMenu::show(&button, |ui| self.parts(ui, button.id, color));
        *color != was
    }

    fn parts(self, ui: &mut Ui, id: Id, color: &mut [u8; 4]) {
        // A gray has no hue: the one that it had is kept until it has another.
        let id = id.with(stringify!(HsvaGamma));
        let kept = ui.data(|data| data.get_temp::<([u8; 4], HsvaGamma)>(id));
        let mut now = match kept {
            Some((known, parts)) if known == *color => parts,
            _ => HsvaGamma::from(Hsva::from_srgba_unmultiplied(*color)),
        };
        let HsvaGamma { h, s, v, .. } = now;
        let of = |h, s, v, a| Color32::from(Hsva::from(HsvaGamma { h, s, v, a }));
        let mut is_changed = false;
        let mut slide = |ui: &mut Ui, label, value: &mut f32, band: &dyn Fn(f32) -> Color32| {
            is_changed |= YuragiSlider::new(label).show(ui, value, band).changed();
            ui.add_space(YuragiSpacing::GAP_4);
        };
        slide(ui, self.words.hue, &mut now.h, &|at| of(at, 1.0, 1.0, 1.0));
        slide(ui, self.words.saturation, &mut now.s, &|at| of(h, at, v, 1.0));
        slide(ui, self.words.light, &mut now.v, &|at| of(h, s, at, 1.0));
        slide(ui, self.words.solid, &mut now.a, &|at| of(h, s, v, at));
        if is_changed {
            *color = Hsva::from(now).to_srgba_unmultiplied();
            ui.data_mut(|data| data.insert_temp(id, (*color, now)));
        }
        code(ui, self.words.code, id, color);
    }
}

fn swatch(ui: &mut Ui, label: &str, color: [u8; 4]) -> Response {
    let size = vec2(ui.available_width(), YuragiSizes::CONTROL);
    let (place, response) = ui.allocate_exact_size(size, Sense::click());
    let text = YuragiColorCode::write(color);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, [label, &text].join(": ")));
    let colors = YuragiColors::of(ui.ctx());
    let line = Stroke::new(YuragiBorders::THIN, colors.border);
    let radius = YuragiRadius::CONTROL;
    ui.painter().rect(place, radius, colors.surface, line, StrokeKind::Inside);
    let sample = place.shrink(YuragiSpacing::GAP_8);
    let sample = Rect::from_min_size(sample.min, vec2(YuragiSizes::ICON * 2.0, sample.height()));
    let [red, green, blue, solid] = color;
    let fill = Color32::from_rgba_unmultiplied(red, green, blue, solid);
    ui.painter().rect(sample, radius / 2.0, fill, line, StrokeKind::Outside);
    ui.painter().text(
        egui::pos2(sample.right() + YuragiSpacing::GAP_8, place.center().y),
        egui::Align2::LEFT_CENTER,
        &text,
        YuragiTypography::BODY.font(),
        colors.text,
    );
    YuragiFocusRing::show(ui, &response, radius);
    YuragiTooltip::show(response, label)
}

/// The code can be half written: it counts when it is a color.
fn code(ui: &mut Ui, label: &str, id: Id, color: &mut [u8; 4]) {
    let draft = id.with(label);
    let mut text = ui
        .data(|data| data.get_temp::<String>(draft))
        .unwrap_or_else(|| YuragiColorCode::write(*color));
    let field = YuragiTextField::new(label).show(ui, &mut text);
    if field.changed()
        && let Some(new) = YuragiColorCode::read(&text)
    {
        *color = new;
    }
    // Asked before: the focus is in the same place as the data.
    let is_open = field.has_focus();
    ui.data_mut(|data| {
        if is_open {
            data.insert_temp(draft, text);
        } else {
            data.remove::<String>(draft);
        }
    });
}
