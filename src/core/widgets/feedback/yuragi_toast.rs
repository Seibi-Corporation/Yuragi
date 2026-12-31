use egui::{Align2, Area, Context, CursorIcon, Id, Order, Rect, Sense, vec2};

use super::{YuragiNotice, YuragiTone};
use crate::core::theme::{YuragiMotion, YuragiSizes, YuragiSpacing};

/// A message that floats at the bottom of a place, in the middle. It leaves
/// when it is swiped to either side, or with its button. It never leaves by
/// itself: nobody has to hurry to read it.
#[must_use]
pub struct YuragiToast<'a> {
    message: &'a str,
    tone: YuragiTone,
    close: &'a str,
    action: Option<&'a str>,
}

/// How a toast left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YuragiToastEnd {
    Closed,
    /// With the button of its action.
    Acted,
}

/// Where a toast is on its way in, aside or out.
#[derive(Debug, Clone, Copy, Default)]
struct Flight {
    /// From 0, not here yet, to 1.
    arrived: f32,
    aside: f32,
    is_leaving: bool,
}

impl<'a> YuragiToast<'a> {
    /// `close` is the name of the button.
    pub const fn new(message: &'a str, tone: YuragiTone, close: &'a str) -> Self {
        Self { message, tone, close, action: None }
    }

    /// Something to do about it, as to undo.
    pub const fn action(mut self, action: &'a str) -> Self {
        self.action = Some(action);
        self
    }

    /// Shows it over `place`. Says how it left, once.
    pub fn show(self, ctx: &Context, place: Rect) -> Option<YuragiToastEnd> {
        let id = Id::unique(("yuragi_toast", self.message));
        let mut flight: Flight = ctx.data(|data| data.get_temp(id)).unwrap_or_default();
        flight.go_on(ctx, place.width());

        let soft = 1.0 - (1.0 - flight.arrived).powi(2);
        let away = (flight.aside.abs() / (place.width() / 2.0)).min(1.0);
        let below = (1.0 - soft) * YuragiSpacing::GAP_24;
        let foot = place.center_bottom() + vec2(flight.aside, below - YuragiSpacing::GAP_16);
        let area = Area::new(id)
            .order(Order::Middle)
            .pivot(Align2::CENTER_BOTTOM)
            .fixed_pos(foot)
            .constrain(false)
            // The button is the way of the keyboard.
            .sense(Sense::drag() - Sense::FOCUSABLE)
            .show(ctx, |ui| {
                ui.set_opacity(soft * (1.0 - away));
                let room = place.width() - 2.0 * YuragiSpacing::GAP_16;
                ui.set_max_width(room.min(YuragiSizes::TOAST));
                YuragiNotice::new(self.message, self.tone).show_closable(
                    ui,
                    self.close,
                    self.action,
                )
            });

        let swipe = &area.response;
        if swipe.hovered() {
            ctx.set_cursor_icon(CursorIcon::Grab);
        }
        if swipe.dragged() {
            ctx.set_cursor_icon(CursorIcon::Grabbing);
            flight.aside += swipe.drag_delta().x;
        } else if swipe.drag_stopped() {
            flight.is_leaving = flight.aside.abs() > YuragiSizes::SWIPE;
        } else if !flight.is_leaving {
            flight.come_back(ctx);
        }
        let is_swiped = flight.is_leaving && away >= 1.0;
        let end = area.inner.or(is_swiped.then_some(YuragiToastEnd::Closed));
        ctx.data_mut(|data| {
            if end.is_some() {
                data.remove::<Flight>(id);
            } else {
                data.insert_temp(id, flight);
            }
        });
        end
    }
}

impl Flight {
    /// Comes in, or goes out to the side it was thrown to.
    fn go_on(&mut self, ctx: &Context, width: f32) {
        let step =
            ctx.input(|input| input.stable_dt.min(YuragiMotion::FAST)) / YuragiMotion::MEDIUM;
        let is_reduced = YuragiMotion::is_reduced(ctx);
        self.arrived = if is_reduced { 1.0 } else { (self.arrived + step).min(1.0) };
        if self.is_leaving {
            self.aside += self.aside.signum() * width * if is_reduced { 1.0 } else { step };
        }
        if self.arrived < 1.0 || self.is_leaving {
            ctx.request_repaint();
        }
    }

    /// Goes back to the middle when it was not thrown far enough.
    fn come_back(&mut self, ctx: &Context) {
        if self.aside.abs() < 1.0 || YuragiMotion::is_reduced(ctx) {
            self.aside = 0.0;
            return;
        }
        let step = ctx.input(|input| input.stable_dt.min(YuragiMotion::FAST));
        self.aside *= (-step / YuragiMotion::FAST).exp();
        ctx.request_repaint();
    }
}
