use egui::{Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};

use super::super::super::super::data::services::DEMO_SIZE;
use super::super::painters::demo_painter::DemoPainter;
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::{YuragiFade, YuragiFocusRing};

/// A small film with its name and a line. The film goes on while the pointer or
/// the keyboard is on it.
#[must_use]
pub struct LessonCard<'a> {
    pub film: YuragiAction,
    pub name: &'a str,
    pub about: &'a str,
    /// Both of them, for who hears the page.
    pub said: &'a str,
    /// It can be pressed, to start something.
    pub is_button: bool,
}

impl LessonCard<'_> {
    pub fn show(self, ui: &mut Ui, width: f32) -> Response {
        let picture = width * DEMO_SIZE[1] / DEMO_SIZE[0];
        let size = vec2(width, picture + YuragiSizes::LESSON_WORDS);
        let sense = if self.is_button { Sense::click() } else { Sense::hover() };
        let (rect, response) = ui.allocate_exact_size(size, sense);
        let role = if self.is_button { Role::Button } else { Role::Label };
        response.widget_info(|| WidgetInfo::labeled(role, true, self.said));
        let colors = YuragiColors::of(ui.ctx());
        let fill = if self.is_button {
            YuragiFade::color(&response, colors.surface, colors.hover, colors.pressed)
        } else {
            colors.surface
        };
        let line = Stroke::new(YuragiBorders::THIN, colors.border);
        ui.painter().rect(rect, YuragiRadius::CONTROL, fill, line, StrokeKind::Inside);
        let gap = YuragiSpacing::GAP_8;
        let area = Rect::from_min_size(rect.min, vec2(width, picture)).shrink(gap);
        let is_seen = response.has_focus() || response.contains_pointer();
        DemoPainter::paint(ui.painter(), area, self.film, moment(ui, &response, is_seen));
        let wide = area.width() - 2.0 * gap;
        let mut corner = area.left_bottom() + vec2(gap, gap);
        let lines = [
            (self.name, YuragiTypography::LABEL, colors.text),
            (self.about, YuragiTypography::CAPTION, colors.muted),
        ];
        for (words, style, color) in lines {
            let galley = ui.painter().layout(words.to_owned(), style.font(), color, wide);
            let height = galley.size().y;
            ui.painter().galley(corner, galley, color);
            corner.y += height + YuragiSpacing::GAP_4;
        }
        if self.is_button {
            YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
        }
        response
    }
}

/// Where its film is: at the end while nobody looks at it.
fn moment(ui: &Ui, response: &Response, is_seen: bool) -> f32 {
    let id = response.id.with("film");
    if !is_seen || YuragiMotion::is_reduced(ui.ctx()) {
        ui.data_mut(|data| data.remove::<f64>(id));
        return 1.0;
    }
    let now = ui.input(|input| input.time);
    let since = ui.data_mut(|data| *data.get_temp_mut_or(id, now));
    let whole = f64::from(YuragiMotion::DEMO + YuragiMotion::REST);
    if now - since > whole * YuragiMotion::DEMO_TIMES {
        return 1.0;
    }
    ui.ctx().request_repaint();
    ((now - since).rem_euclid(whole) / f64::from(YuragiMotion::DEMO)) as f32
}
