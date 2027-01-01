use egui::{
    Align, Align2, Area, Context, Frame, Id, Layout, Order, Rect, Role, Sense, Stroke, StrokeKind,
    Ui, WidgetInfo, vec2,
};

use super::super::super::state::{RecordDesk, RecordStage, SoundRoom};
use super::super::motion::film_panel::clock;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiText};

/// What the recording does now, and the buttons to rest it and to end it.
pub struct RecordStrip;

impl RecordStrip {
    /// In a bar of its own, where it covers nothing.
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, desk: &mut RecordDesk, room: &mut SoundRoom) {
        desk.is_shown = true;
        let colors = YuragiColors::of(ui.ctx());
        let stage = desk.stage(ui.input(|input| input.time));
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_12;
            ui.add_space(YuragiSpacing::GAP_8);
            mark(ui, stage);
            let words = match stage {
                RecordStage::Nothing => return,
                RecordStage::Soon(seconds) => {
                    texts.record_soon(&seconds.ceil().max(1.0).to_string())
                }
                RecordStage::Live => texts.record_now.to_owned(),
                RecordStage::Resting => texts.record_resting.to_owned(),
                RecordStage::Saving => texts.record_saving.to_owned(),
            };
            YuragiText::new(&words, YuragiTypography::LABEL).show(ui);
            if matches!(stage, RecordStage::Live | RecordStage::Resting) {
                let time = clock(desk.seconds());
                YuragiText::new(&time, YuragiTypography::LABEL).color(colors.muted).show(ui);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Apart from the edge, for their rings.
                ui.add_space(YuragiSpacing::GAP_8);
                buttons(ui, texts, desk, room, stage);
                if let Some(level) = desk.level().filter(|_| stage == RecordStage::Live) {
                    meter(ui, texts, level);
                }
            });
        });
    }

    /// Over the screens that have no bar for it.
    pub fn float(ctx: &Context, texts: &YuragiTexts, desk: &mut RecordDesk, room: &mut SoundRoom) {
        let colors = YuragiColors::of(ctx);
        let line = Stroke::new(YuragiBorders::THIN, colors.border);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(line)
            .corner_radius(YuragiRadius::PANEL)
            .inner_margin(YuragiSpacing::GAP_4);
        let away = vec2(0.0, -YuragiSpacing::GAP_16);
        let room_wide = ctx.content_rect().width() - 2.0 * YuragiSpacing::GAP_16;
        Area::new(Id::unique("yuragi_record"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, away)
            .show(ctx, |ui| {
                frame.show(ui, |ui| {
                    ui.set_width(YuragiSizes::RECORD_BAR.min(room_wide));
                    ui.set_height(YuragiSizes::CONTROL + 2.0 * YuragiSpacing::GAP_4);
                    Self::show(ui, texts, desk, room);
                });
            });
    }
}

/// Red and round while it records, as in every camera. Resting, two bars.
fn mark(ui: &mut Ui, stage: RecordStage) {
    let colors = YuragiColors::of(ui.ctx());
    let (place, _) =
        ui.allocate_exact_size(vec2(YuragiSizes::ICON, YuragiSizes::ICON), Sense::hover());
    let radius = YuragiSizes::RECORD_DOT;
    if stage == RecordStage::Resting {
        for side in [-0.5, 0.5] {
            let middle = place.center() + vec2(side * 2.0 * radius, 0.0);
            let bar = Rect::from_center_size(middle, vec2(radius, 2.0 * radius));
            ui.painter().rect_filled(bar, 0.0, colors.text);
        }
    } else if stage == RecordStage::Live {
        ui.painter().circle_filled(place.center(), radius, colors.error.text);
    } else {
        let line = Stroke::new(YuragiBorders::THICK, colors.error.text);
        ui.painter().circle_stroke(place.center(), radius, line);
    }
}

fn buttons(
    ui: &mut Ui,
    texts: &YuragiTexts,
    desk: &mut RecordDesk,
    room: &mut SoundRoom,
    stage: RecordStage,
) {
    match stage {
        RecordStage::Soon(_) => {
            let cancel = YuragiButton::new(texts.common_cancel, YuragiButtonVariant::Secondary);
            if cancel.compact().show(ui).clicked() {
                desk.open_or_stop(room);
            }
        }
        RecordStage::Live | RecordStage::Resting => {
            let stop = YuragiButton::new(texts.record_stop, YuragiButtonVariant::Primary);
            if stop.compact().show(ui).clicked() {
                desk.stop(room);
            }
            let is_live = stage == RecordStage::Live;
            let words = if is_live { texts.record_pause } else { texts.record_go_on };
            let turn = YuragiButton::new(words, YuragiButtonVariant::Secondary);
            if turn.compact().show(ui).clicked() {
                desk.turn();
            }
        }
        RecordStage::Nothing | RecordStage::Saving => {}
    }
}

/// So the person sees that they are heard before it is too late.
fn meter(ui: &mut Ui, texts: &YuragiTexts, level: f32) {
    let size = vec2(YuragiSizes::RECORD_LEVEL, YuragiSizes::PROGRESS);
    if ui.available_width() < size.x {
        return;
    }
    let (place, response) = ui.allocate_exact_size(size, Sense::hover());
    let colors = YuragiColors::of(ui.ctx());
    let line = Stroke::new(YuragiBorders::THIN, colors.muted);
    let radius = YuragiSizes::PROGRESS / 2.0;
    ui.painter().rect(place, radius, colors.background, line, StrokeKind::Inside);
    // The ear counts in steps of twice as loud: a low voice is seen too.
    let part = level.clamp(0.0, 1.0).sqrt();
    let full = Rect::from_min_size(place.min, vec2(place.width() * part, place.height()));
    ui.painter().with_clip_rect(full).rect_filled(place, radius, colors.selection);
    response.widget_info(|| WidgetInfo::labeled(Role::Meter, true, texts.record_level));
}
