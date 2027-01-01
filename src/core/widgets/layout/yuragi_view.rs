use egui::scroll_area::ScrollSource;
use egui::{
    Context, EventFilter, Frame, Key, Modifiers, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind,
    Ui, UiBuilder, UiKind, UiStackInfo, Vec2, WidgetInfo,
};

use super::super::YuragiFocusRing;
use crate::core::theme::{YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing};

/// Something to look at that can be larger than its place: it moves with the
/// wheel, by pulling it, and with the arrows when the keyboard is on it.
pub struct YuragiView<'a> {
    name: &'a str,
    about: &'a str,
}

impl<'a> YuragiView<'a> {
    /// `about` is what it shows, for who does not see it.
    #[must_use]
    pub const fn new(name: &'a str, about: &'a str) -> Self {
        Self { name, about }
    }

    pub fn show(self, ui: &mut Ui, size: Vec2, content: impl FnOnce(&mut Ui)) {
        let (place, _) = ui.allocate_exact_size(size, Sense::hover());
        let id = ui.scope_id().with(self.name);
        let response = ui.interact(place, id, Sense::focusable_noninteractive());
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, self.about));
        let colors = YuragiColors::of(ui.ctx());
        let line = Stroke::new(YuragiBorders::THIN, colors.border);
        let radius = YuragiRadius::CONTROL;
        ui.painter().rect(place, radius, colors.background, line, StrokeKind::Inside);
        let by = if response.has_focus() { arrows(ui.ctx(), response.id) } else { Vec2::ZERO };
        let inside = place.shrink(YuragiSpacing::GAP_12);
        // The edges that fade out are of this color.
        let under =
            UiStackInfo::new(UiKind::Frame).with_frame(Frame::new().fill(colors.background));
        let builder = UiBuilder::new().id_salt(self.name).max_rect(inside).ui_stack_info(under);
        let mut inner = ui.new_child(builder);
        let scroll = ScrollArea::both().scroll_source(ScrollSource::ALL);
        scroll.id_salt(self.name).auto_shrink(false).show(&mut inner, |ui| {
            if by != Vec2::ZERO {
                ui.scroll_with_delta(by * YuragiSizes::VIEW_STEP);
            }
            content(ui);
        });
        YuragiFocusRing::show(ui, &response, radius);
    }

    /// The place of something in the middle, or the whole place if it is larger.
    #[must_use]
    pub fn middle(ui: &Ui, size: Vec2) -> Rect {
        let room = ui.available_rect_before_wrap();
        Rect::from_center_size(room.center(), size)
            .translate((size - room.size()).max(Vec2::ZERO) / 2.0)
    }
}

/// Where the arrows that were pressed take what is seen.
fn arrows(ctx: &Context, id: egui::Id) -> Vec2 {
    let filter =
        EventFilter { horizontal_arrows: true, vertical_arrows: true, ..EventFilter::default() };
    ctx.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
    let ways = [
        (Key::ArrowDown, Vec2::UP),
        (Key::ArrowUp, Vec2::DOWN),
        (Key::ArrowRight, Vec2::LEFT),
        (Key::ArrowLeft, Vec2::RIGHT),
    ];
    ctx.input_mut(|input| {
        let pressed = ways.iter().filter(|(key, _)| input.consume_key(Modifiers::NONE, *key));
        pressed.fold(Vec2::ZERO, |sum, (_, way)| sum + *way)
    })
}
