use egui::{Align2, Response, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, vec2};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::brand::YuragiIconView;
use crate::core::widgets::interaction::{YuragiFade, YuragiFocusRing};
use crate::core::widgets::text::YuragiLabelRows;

/// Something that is on or off, with its name beside.
#[must_use]
pub struct YuragiCheck<'a> {
    label: &'a str,
    is_on: bool,
}

impl<'a> YuragiCheck<'a> {
    pub const fn new(label: &'a str, is_on: bool) -> Self {
        Self { label, is_on }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let colors = YuragiColors::of(ui.ctx());
        let side = Vec2::splat(YuragiSizes::ICON);
        let width = ui.available_width();
        // Long words go on below: they never leave the control.
        let room = width - side.x - YuragiSpacing::GAP_24;
        let words = ui.painter().layout(
            self.label.to_owned(),
            YuragiTypography::BODY.font(),
            colors.text,
            room,
        );
        let size = vec2(width, YuragiLabelRows::height(&words));
        let (place, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, true, self.is_on, self.label));
        let fill = YuragiFade::color(&response, colors.surface, colors.hover, colors.pressed);
        let radius = YuragiRadius::CONTROL;
        ui.painter().rect_filled(place, radius, fill);
        let start = place.left_center() + vec2(YuragiSpacing::GAP_8, 0.0);
        let mark = Align2::LEFT_CENTER.anchor_size(start, side);
        let line = Stroke::new(YuragiBorders::THIN, colors.border);
        let inside = if self.is_on { colors.primary.rest } else { colors.surface };
        ui.painter().rect(mark, radius / 2.0, inside, line, StrokeKind::Inside);
        if self.is_on {
            let check = mark.shrink(YuragiBorders::THICK);
            YuragiIconView::paint(ui.painter(), YuragiIcons::CHECK, check, colors.primary.text);
        }
        let start = mark.right_center() + vec2(YuragiSpacing::GAP_8, 0.0);
        let words_at = Align2::LEFT_CENTER.anchor_size(start, words.size()).min;
        ui.painter().galley(words_at, words, colors.text);
        YuragiFocusRing::show(ui, &response, radius);
        response
    }
}
