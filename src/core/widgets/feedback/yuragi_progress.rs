use egui::{Rect, Response, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};

use crate::core::theme::{YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes};

/// How much of something is done. It says it in words too.
#[must_use]
pub struct YuragiProgress<'a> {
    /// From 0 to 1.
    done: f32,
    label: &'a str,
}

impl<'a> YuragiProgress<'a> {
    pub const fn new(done: f32, label: &'a str) -> Self {
        Self { done, label }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let size = vec2(ui.available_width(), YuragiSizes::PROGRESS);
        let (area, response) = ui.allocate_exact_size(size, Sense::hover());
        let colors = YuragiColors::of(ui.ctx());
        let line = Stroke::new(YuragiBorders::THIN, colors.muted);
        let radius = YuragiRadius::CONTROL.min(YuragiSizes::PROGRESS / 2.0);
        ui.painter().rect(area, radius, colors.background, line, StrokeKind::Inside);
        let width = area.width() * self.done.clamp(0.0, 1.0);
        if width >= 1.0 {
            let full = Rect::from_min_size(area.min, vec2(width, area.height()));
            ui.painter().with_clip_rect(full).rect_filled(area, radius, colors.selection);
        }
        response.widget_info(|| WidgetInfo::labeled(Role::ProgressIndicator, true, self.label));
        response
    }
}
