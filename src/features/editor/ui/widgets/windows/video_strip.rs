use egui::{Align, Layout, Ui};

use super::super::super::state::VideoDesk;
use super::super::motion::film_panel::clock;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiColors, YuragiMotion, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiProgress, YuragiText};

/// How the video goes, in the bar of below: it never covers the canvas.
pub struct VideoStrip;

impl VideoStrip {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, desk: &mut VideoDesk) {
        let Some(work) = &desk.work else { return };
        let part = work.progress.part();
        let percent = texts.video_percent(&(part * YuragiMotion::HUNDRED).floor().to_string());
        let passed = ui.input(|input| input.time) - work.started;
        // Before a little is done, nobody knows how long it takes.
        let is_known = part > 0.0 && passed > f64::from(YuragiMotion::VIDEO_GUESS);
        let left = (passed as f32 * (1.0 - part) / part.max(f32::EPSILON)).ceil();
        let note =
            if is_known { texts.video_left(&clock(left)) } else { texts.video_go_on.to_owned() };
        let muted = YuragiColors::of(ui.ctx()).muted;
        let row = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_12;
            YuragiText::new(texts.video_working, YuragiTypography::LABEL).show(ui);
            YuragiText::new(&percent, YuragiTypography::LABEL).color(muted).show(ui);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Apart from the buttons beside it.
                ui.add_space(YuragiSpacing::GAP_8);
                let cancel = YuragiButton::new(texts.common_cancel, YuragiButtonVariant::Secondary);
                let leaves = cancel.show(ui).clicked();
                // In a narrow window the bar is worth more.
                if ui.available_width() > YuragiSizes::VIDEO_NOTE {
                    YuragiText::new(&note, YuragiTypography::CAPTION).color(muted).show(ui);
                }
                YuragiProgress::new(part, &texts.video_told(&percent)).show(ui);
                leaves
            })
            .inner
        };
        if row(ui) {
            desk.leave();
        }
    }
}
