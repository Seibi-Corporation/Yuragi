use egui::text::{LayoutJob, TextWrapping};
use egui::{Align2, Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo, vec2};

use crate::core::theme::{
    YuragiColors, YuragiIcon, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::brand::YuragiIconView;
use crate::core::widgets::interaction::{YuragiFade, YuragiFocusRing};

/// What draws itself in a place.
type Painting<'a> = &'a dyn Fn(&Ui, Rect);

/// Something that can be done, in a row: its drawing, its name, and at the end
/// its keys or what it is.
#[must_use]
pub struct YuragiMenuRow<'a> {
    label: &'a str,
    note: &'a str,
    icon: Option<YuragiIcon>,
    picture: Option<Painting<'a>>,
    is_enabled: bool,
    is_first: bool,
}

impl<'a> YuragiMenuRow<'a> {
    pub const fn new(label: &'a str) -> Self {
        Self { label, note: "", icon: None, picture: None, is_enabled: true, is_first: false }
    }

    pub const fn note(mut self, note: &'a str) -> Self {
        self.note = note;
        self
    }

    pub const fn icon(mut self, icon: YuragiIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Draws itself in the place of the icon.
    pub const fn picture(mut self, picture: Painting<'a>) -> Self {
        self.picture = Some(picture);
        self
    }

    pub const fn enabled(mut self, is_enabled: bool) -> Self {
        self.is_enabled = is_enabled;
        self
    }

    /// The one that goes when the person presses Enter somewhere else.
    pub const fn first(mut self, is_first: bool) -> Self {
        self.is_first = is_first;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let colors = YuragiColors::of(ui.ctx());
        let size = vec2(ui.available_width(), YuragiSizes::MENU_ROW);
        let sense = if self.is_enabled { Sense::click() } else { Sense::hover() };
        let (place, response) = ui.allocate_exact_size(size, sense);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, self.is_enabled, self.label));
        let rest = if self.is_first { colors.hover } else { colors.surface };
        let fill = if self.is_enabled {
            YuragiFade::color(&response, rest, colors.hover, colors.pressed)
        } else {
            colors.surface
        };
        ui.painter().rect_filled(place, YuragiRadius::CONTROL, fill);
        let ink = if self.is_enabled { colors.text } else { colors.muted };
        let inside = place.shrink2(vec2(YuragiSpacing::GAP_8, 0.0));
        let drawing = Vec2::splat(YuragiSizes::MENU_PICTURE);
        let drawing = Align2::LEFT_CENTER.align_size_within_rect(drawing, inside);
        if let Some(picture) = self.picture {
            picture(ui, drawing);
        } else if let Some(icon) = self.icon {
            let place = Rect::from_center_size(drawing.center(), Vec2::splat(YuragiSizes::ICON));
            YuragiIconView::paint(ui.painter(), icon, place, ink);
        }
        let font = YuragiTypography::CAPTION.font();
        let note = ui.painter().layout_no_wrap(self.note.to_owned(), font, colors.muted);
        let corner = inside.right_center() - vec2(note.size().x, note.size().y / 2.0);
        let end = corner.x - YuragiSpacing::GAP_8;
        ui.painter().galley(corner, note, colors.muted);
        let left = drawing.right() + YuragiSpacing::GAP_8;
        let font = YuragiTypography::BODY.font();
        let mut words = LayoutJob::simple_singleline(self.label.to_owned(), font, ink);
        words.wrap = TextWrapping::truncate_at_width((end - left).max(0.0));
        let words = ui.painter().layout_job(words);
        let corner = egui::pos2(left, place.center().y - words.size().y / 2.0);
        ui.painter().galley(corner, words, ink);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
        response
    }
}
