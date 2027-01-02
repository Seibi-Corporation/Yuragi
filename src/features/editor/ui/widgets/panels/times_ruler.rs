//! The time of the lines of a circuit: how much of it is seen, and the instant
//! that somebody looks at.

use egui::{
    Align2, Context, EventFilter, Id, Key, Modifiers, Rect, Sense, Stroke, Ui, WidgetInfo, pos2,
};

use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiIcons, YuragiMotion, YuragiRadius,
    YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{YuragiFocusRing, YuragiIconButton};

/// What is seen of the time. It goes on with the clock until somebody looks at
/// an instant: then it stays still.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimesView {
    span: usize,
    /// The end of what is seen, and the instant.
    look: Option<(f64, f64)>,
    now: f64,
}

impl TimesView {
    fn id() -> Id {
        Id::unique("yuragi_times_view")
    }

    pub fn of(ctx: &Context, now: f64) -> Self {
        let kept: Option<Self> = ctx.data(|data| data.get_temp(Self::id()));
        let mut view = kept.unwrap_or(Self { span: YuragiMotion::TIMES_FIRST, look: None, now });
        // In another test, that instant did not come yet.
        view.look = view.look.filter(|(end, _)| *end <= now);
        view.now = now;
        view
    }

    pub fn keep(self, ctx: &Context) {
        ctx.data_mut(|data| data.insert_temp(Self::id(), self));
    }

    fn span(self) -> f64 {
        YuragiMotion::TIMES_SPANS[self.span.min(YuragiMotion::TIMES_SPANS.len() - 1)]
    }

    pub fn start(self) -> f64 {
        (self.end() - self.span()).max(0.0)
    }

    pub fn end(self) -> f64 {
        self.look.map_or(self.now, |(end, _)| end)
    }

    /// The instant that is read: the last one, or the one that was chosen.
    pub fn instant(self) -> f64 {
        self.look.map_or(self.now, |(_, instant)| instant)
    }

    pub const fn is_still(self) -> bool {
        self.look.is_some()
    }

    /// Where an instant goes.
    pub fn place(self, time: f64, area: Rect) -> f32 {
        let along = (time - self.start()) / self.span();
        egui::lerp(area.x_range(), along.clamp(0.0, 1.0) as f32)
    }

    fn look_at(&mut self, instant: f64) {
        let end = self.end();
        self.look = Some((end, instant.clamp(self.start(), end)));
    }

    /// The buttons at the left, and the ruler with the times.
    pub fn show(&mut self, ui: &mut Ui, texts: &YuragiTexts, names: Rect, times: Rect) {
        let mut keys = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(names)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        keys.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        let most = YuragiMotion::TIMES_SPANS.len() - 1;
        let key = |ui: &mut Ui, icon, words, is_enabled| {
            YuragiIconButton::new(icon, words).small().enabled(is_enabled).show(ui).clicked()
        };
        if key(&mut keys, YuragiIcons::MINUS, texts.chips_times_more, self.span < most) {
            self.span += 1;
        }
        if key(&mut keys, YuragiIcons::PLUS, texts.chips_times_less, self.span > 0) {
            self.span -= 1;
            // What is looked at stays in view.
            if let Some((end, instant)) = self.look {
                self.look = Some((end.min(instant + self.span() / 2.0), instant));
            }
        }
        if key(&mut keys, YuragiIcons::PLAY, texts.chips_times_live, self.is_still()) {
            self.look = None;
        }
        self.ruler(ui, texts, times);
    }

    fn ruler(&mut self, ui: &Ui, texts: &YuragiTexts, area: Rect) {
        let response = ui.interact(area, Self::id().with("ruler"), Sense::click_and_drag());
        if let Some(pointer) = response.interact_pointer_pos() {
            let along = f64::from((pointer.x - area.left()) / area.width().max(1.0));
            self.look_at(self.start() + along * self.span());
        }
        if response.has_focus() {
            let by = arrows(ui, response.id);
            if by != 0.0 {
                self.look_at(self.instant() + by * self.span());
            }
        }
        let words = texts.chips_times_instant(&seconds(self.instant()));
        response.widget_info(|| WidgetInfo::slider(true, self.instant(), &words));
        let colors = YuragiColors::of(ui.ctx());
        let wide = f64::from(area.width().max(1.0)) / self.span();
        let room = f64::from(YuragiSizes::TIMES_TICK);
        let ticks = YuragiMotion::TIMES_TICKS;
        let step = ticks.into_iter().find(|step| step * wide >= room);
        let step = step.unwrap_or(ticks[ticks.len() - 1]);
        let painter = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
        let line = Stroke::new(YuragiBorders::THIN, colors.border);
        let mut tick = (self.start() / step).ceil() as u32;
        while f64::from(tick) * step <= self.start() + self.span() {
            let time = f64::from(tick) * step;
            let x = self.place(time, area);
            painter.vline(x, area.center().y..=area.bottom(), line);
            let place = pos2(x + YuragiSpacing::GAP_4, area.center().y);
            let words = texts.chips_seconds(&seconds(time));
            let font = YuragiTypography::CAPTION.font();
            painter.text(place, Align2::LEFT_CENTER, words, font, colors.muted);
            tick += 1;
        }
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    }

    /// The line of the instant, over all the others.
    pub fn mark(self, ui: &Ui, area: Rect) {
        if self.is_still() {
            let line = Stroke::new(YuragiCanvas::CONNECTOR, YuragiColors::of(ui.ctx()).text);
            ui.painter().vline(self.place(self.instant(), area), area.y_range(), line);
        }
    }
}

/// With two digits after the point, at the most.
pub fn seconds(time: f64) -> String {
    let hundred = f64::from(YuragiMotion::HUNDRED);
    ((time * hundred).round() / hundred).to_string()
}

fn arrows(ui: &Ui, id: Id) -> f64 {
    let filter = EventFilter { horizontal_arrows: true, ..EventFilter::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
    let [little, lot] = YuragiMotion::SLIDER_STEPS.map(f64::from);
    let mut by = 0.0;
    ui.input_mut(|input| {
        for (modifiers, step) in [(Modifiers::SHIFT, lot), (Modifiers::NONE, little)] {
            by += if input.consume_key(modifiers, Key::ArrowRight) { step } else { 0.0 };
            by -= if input.consume_key(modifiers, Key::ArrowLeft) { step } else { 0.0 };
        }
    });
    by
}
