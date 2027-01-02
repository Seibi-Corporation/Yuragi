use egui::{Context, Frame, Id, Modal, ScrollArea, Stroke, Ui};

use crate::core::theme::{YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing};
use crate::core::widgets::layout::YuragiScroll;

/// A window over everything, which has to be answered before going on. In a
/// small window its content scrolls.
pub struct YuragiModal;

impl YuragiModal {
    /// The content scrolls if it has to; the answers are always in view.
    /// Also says if the person left it, with Escape or a click outside.
    pub fn show<R>(
        ctx: &Context,
        width: f32,
        content: impl FnOnce(&mut Ui),
        answers: impl FnOnce(&mut Ui) -> R,
    ) -> (R, bool) {
        let colors = YuragiColors::of(ctx);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.border))
            .corner_radius(YuragiRadius::PANEL)
            .inner_margin(YuragiSpacing::GAP_16);
        // A small window makes it narrower.
        let widest = ctx.content_rect().width() - 2.0 * YuragiSpacing::GAP_32;
        let width = width.min(widest);
        let room = ctx.content_rect().height() - 2.0 * YuragiSpacing::GAP_32;
        let id = Id::unique("yuragi_modal");
        // As tall as the window allows, or it would scroll before it has to.
        let area = Modal::default_area(id).default_size([width, room]);
        let modal = Modal::new(id).area(area).frame(frame).show(ctx, |ui| {
            ui.set_width(width);
            // The answers take more than one row when they do not fit in it.
            let taken = ui.data(|data| data.get_temp(id)).unwrap_or(YuragiSizes::CONTROL);
            // Room for the focus ring, which the edge would cut.
            let inset = Frame::new().inner_margin(YuragiSpacing::GAP_8);
            let scroll = ScrollArea::vertical().max_height(room - taken);
            YuragiScroll::show(scroll, ui, |ui| inset.show(ui, content));
            let below = inset.show(ui, |ui| ui.horizontal_wrapped(answers).inner);
            let height = below.response.rect.height() + ui.spacing().item_spacing.y;
            ui.data_mut(|data| data.insert_temp(id, height));
            below.inner
        });
        let left = modal.should_close();
        (modal.inner, left)
    }
}
