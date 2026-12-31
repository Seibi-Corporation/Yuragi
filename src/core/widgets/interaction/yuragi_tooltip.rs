use egui::{EventFilter, Frame, Id, Key, Response, Stroke, Tooltip, Ui};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::text::YuragiText;

/// The name of a control, or its keys, next to it (WCAG 1.4.13). It comes with
/// the pointer and also with the keyboard, it stays while the pointer goes over
/// it, and Escape takes it away without leaving the control.
pub struct YuragiTooltip;

/// A line, and what is drawn under it.
pub type YuragiAbout<'a> = Option<(&'a str, &'a dyn Fn(&mut Ui))>;

impl YuragiTooltip {
    pub fn show(response: Response, words: &str) -> Response {
        Self::show_about(response, words, None)
    }

    /// The same, with what it does: a line and a drawing.
    pub fn show_about(response: Response, words: &str, about: YuragiAbout<'_>) -> Response {
        let ctx = &response.ctx;
        let id = response.id.with("yuragi_tooltip");
        let now = ctx.input(|input| input.time);
        let is_reached = response.has_focus();
        let is_near = response.hovered();
        if !is_reached && !is_near && !response.contains_pointer() {
            // The next time it begins again.
            if !Tooltip::was_tooltip_open_last_frame(ctx, response.id) {
                ctx.data_mut(|data| data.remove::<Seen>(id));
            }
        }
        if (is_reached || is_near) && ctx.input(|input| input.key_pressed(Key::Escape)) {
            ctx.data_mut(|data| data.insert_temp(id, Seen::Closed));
        }
        let seen: Option<Seen> = ctx.data(|data| data.get_temp(id));
        if seen == Some(Seen::Closed) {
            let filter = EventFilter::default();
            ctx.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
            return response;
        }
        if is_reached && !is_near {
            Self::by_keyboard(&response, id, (seen, now), words, about);
        } else {
            let tooltip = Tooltip::for_enabled(&response);
            Self::content(tooltip, &response, words, about);
        }
        response
    }

    fn by_keyboard(
        response: &Response,
        id: Id,
        (seen, now): (Option<Seen>, f64),
        words: &str,
        about: YuragiAbout<'_>,
    ) {
        let ctx = &response.ctx;
        let Some(Seen::Since(since)) = seen else {
            ctx.data_mut(|data| data.insert_temp(id, Seen::Since(now)));
            ctx.request_repaint_after_secs(YuragiMotion::TOOLTIP);
            return;
        };
        let left = f64::from(YuragiMotion::TOOLTIP) - (now - since);
        if left > 0.0 {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            return;
        }
        // Escape only takes the name away, and the keyboard stays here.
        let filter = EventFilter { escape: true, ..Default::default() };
        ctx.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
        let place = response.rect;
        let tooltip = Tooltip::always_open(ctx.clone(), response.layer_id, response.id, place);
        Self::content(tooltip, response, words, about);
    }

    fn content(tooltip: Tooltip<'_>, response: &Response, words: &str, about: YuragiAbout<'_>) {
        // As the text and the background, the other way around: it stands out
        // from whatever is under it.
        let colors = YuragiColors::of(&response.ctx);
        let frame = Frame::new()
            .fill(colors.text)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.surface))
            .corner_radius(YuragiRadius::CONTROL)
            .inner_margin(egui::vec2(YuragiSpacing::GAP_8, YuragiSpacing::GAP_4));
        let mut tooltip = tooltip.gap(YuragiSpacing::GAP_8).width(YuragiSizes::TOOLTIP);
        tooltip.popup = tooltip.popup.frame(frame);
        tooltip.show(|ui| {
            let Some((more, picture)) = about else {
                YuragiText::new(words, YuragiTypography::CAPTION).color(colors.surface).show(ui);
                return;
            };
            ui.add_space(YuragiSpacing::GAP_4);
            YuragiText::new(words, YuragiTypography::LABEL).color(colors.surface).show(ui);
            YuragiText::new(more, YuragiTypography::CAPTION).color(colors.surface).show(ui);
            picture(ui);
            ui.add_space(YuragiSpacing::GAP_4);
        });
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Seen {
    /// The keyboard came at this moment.
    Since(f64),
    /// The person took it away.
    Closed,
}
