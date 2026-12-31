use egui::{Margin, Rect, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, vec2};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::interaction::YuragiFocusRing;
use crate::core::widgets::text::YuragiText;

/// A long text with its name above. It never gets taller than its room: what
/// does not fit goes along inside.
#[must_use]
pub struct YuragiCodeField<'a> {
    label: &'a str,
    height: f32,
    takes_focus: bool,
}

impl<'a> YuragiCodeField<'a> {
    pub const fn new(label: &'a str, height: f32) -> Self {
        Self { label, height, takes_focus: false }
    }

    /// The keyboard goes to it.
    pub const fn with_focus(mut self) -> Self {
        self.takes_focus = true;
        self
    }

    /// Says if the person changed it.
    pub fn show(self, ui: &mut Ui, text: &mut String) -> bool {
        let colors = YuragiColors::of(ui.ctx());
        YuragiText::new(self.label, YuragiTypography::CAPTION).color(colors.muted).show(ui);
        let height = self.height.max(YuragiSizes::CONTROL);
        let size = vec2(ui.available_width(), height);
        let (place, _) = ui.allocate_exact_size(size, Sense::hover());
        let line = Stroke::new(YuragiBorders::THIN, colors.border);
        let fill = colors.surface;
        ui.painter().rect(place, YuragiRadius::CONTROL, fill, line, StrokeKind::Inside);
        let inside = place.shrink(YuragiSpacing::GAP_4);
        let mut inner = ui.new_child(UiBuilder::new().id_salt(self.label).max_rect(inside));
        let scroll = ScrollArea::vertical().auto_shrink(false).max_height(inside.height());
        let response = scroll.show(&mut inner, |ui| {
            let margin = Margin::from(vec2(YuragiSpacing::GAP_8, YuragiSpacing::GAP_4));
            let rows = (inside.height() / YuragiTypography::BODY.line).floor();
            let field = TextEdit::multiline(text)
                .frame(egui::Frame::NONE.inner_margin(margin))
                .text_color(colors.text)
                .desired_rows((rows as usize).saturating_sub(1))
                .desired_width(f32::INFINITY);
            ui.add(field)
        });
        let mut response = response.inner;
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_label(self.label);
            node.set_bounds(bounds(place));
        });
        if self.takes_focus {
            response.request_focus();
        }
        let changed = response.changed();
        // Around all of it, and not around the lines that are out of view.
        response.rect = place;
        response.interact_rect = place;
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
        changed
    }
}

/// Where it is for who hears the screen.
fn bounds(place: Rect) -> egui::accesskit::Rect {
    egui::accesskit::Rect {
        x0: place.min.x.into(),
        y0: place.min.y.into(),
        x1: place.max.x.into(),
        y1: place.max.y.into(),
    }
}
