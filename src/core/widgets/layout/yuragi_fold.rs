use egui::text::{LayoutJob, TextWrapping};
use egui::{Align2, Response, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};

use crate::core::theme::{
    YuragiColors, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{YuragiFade, YuragiFocusRing, YuragiIconView, YuragiTooltip};

/// The name of a branch of a tree, that opens and closes.
pub struct YuragiFold<'a> {
    name: &'a str,
    is_open: bool,
}

impl<'a> YuragiFold<'a> {
    #[must_use]
    pub const fn new(name: &'a str, is_open: bool) -> Self {
        Self { name, is_open }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let inset = YuragiSpacing::GAP_4;
        let size = vec2(ui.available_width() - 2.0 * inset, YuragiSizes::CONTROL_SMALL);
        let place = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(inset);
            ui.allocate_exact_size(size, Sense::click())
        });
        let (rect, response) = place.inner;
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), self.name));
        ui.ctx().accesskit_node_builder(response.id, |node| node.set_expanded(self.is_open));
        let colors = YuragiColors::of(ui.ctx());
        let fill = YuragiFade::color(&response, colors.surface, colors.hover, colors.pressed);
        ui.painter().rect_filled(rect, YuragiRadius::CONTROL, fill);
        let icon = if self.is_open { YuragiIcons::EXPAND } else { YuragiIcons::FOLDED };
        let side = Vec2::splat(YuragiSizes::ICON);
        let mark = Align2::LEFT_CENTER.anchor_size(rect.left_center(), side);
        YuragiIconView::paint(ui.painter(), icon, mark, colors.text);
        let font = YuragiTypography::LABEL.font();
        let mut words = LayoutJob::simple_singleline(self.name.to_owned(), font, colors.text);
        let left = mark.right() + inset;
        words.wrap = TextWrapping::truncate_at_width(rect.right() - left);
        let words = ui.painter().layout_job(words);
        let is_cut = words.elided;
        let corner = pos2(left, rect.center().y - words.size().y / 2.0);
        ui.painter().galley(corner, words, colors.text);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
        if is_cut { YuragiTooltip::show(response, self.name) } else { response }
    }
}
