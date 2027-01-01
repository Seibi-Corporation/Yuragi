use egui::{Context, Rect, Ui};

use super::super::super::state::VideoDesk;
use super::super::motion::film_panel::clock;
use crate::core::errors::Failure;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::video::VideoQuality;
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiModal, YuragiText,
    YuragiToast, YuragiTone,
};

/// How the video is wanted, and how it went.
pub struct VideoWindow;

impl VideoWindow {
    /// `seconds` is how long the timeline is, or nothing when there is no
    /// drawing.
    pub fn show(
        ctx: &Context,
        texts: &YuragiTexts,
        desk: &mut VideoDesk,
        seconds: Option<f32>,
        place: Rect,
    ) {
        desk.go_on();
        if let Some(done) = desk.done() {
            let (message, tone) = said(done, texts);
            let toast = YuragiToast::new(&message, tone, texts.common_close);
            if toast.show(ctx, place).is_some() {
                desk.close();
            }
        }
        if desk.is_open {
            order(ctx, texts, desk, seconds);
        }
    }
}

fn said(done: &Result<std::path::PathBuf, Failure>, texts: &YuragiTexts) -> (String, YuragiTone) {
    match done {
        Ok(path) => {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            (texts.video_done(&name), YuragiTone::Success)
        }
        Err(failure) => (failure.message(texts).to_owned(), YuragiTone::Error),
    }
}

fn order(ctx: &Context, texts: &YuragiTexts, desk: &mut VideoDesk, seconds: Option<f32>) {
    let quality = &mut desk.quality;
    let content = |ui: &mut Ui| {
        let muted = YuragiColors::of(ui.ctx()).muted;
        YuragiText::new(texts.video_title, YuragiTypography::TITLE_2).show(ui);
        let Some(seconds) = seconds else {
            YuragiText::body(texts.video_empty).color(muted).show(ui);
            return;
        };
        YuragiText::body(texts.video_hint).color(muted).show(ui);
        ui.add_space(YuragiSpacing::GAP_12);
        let choices =
            VideoQuality::ALL.map(|one| YuragiChoice { value: one, label: name(one, texts)[0] });
        let list = YuragiChoiceGroup::new(texts.video_quality, &choices);
        if let Some(chosen) = list.show(ui, *quality) {
            *quality = chosen;
        }
        ui.add_space(YuragiSpacing::GAP_4);
        YuragiText::body(name(*quality, texts)[1]).color(muted).show(ui);
        ui.add_space(YuragiSpacing::GAP_12);
        let lasts = texts.video_lasts(&clock(seconds));
        YuragiText::new(&lasts, YuragiTypography::LABEL).show(ui);
    };
    let ((starts, cancels), left) = YuragiModal::show(ctx, YuragiSizes::DIALOG, content, |ui| {
        let start = YuragiButton::new(texts.video_start, YuragiButtonVariant::Primary);
        let starts = seconds.is_some() && start.show(ui).clicked();
        let words = if seconds.is_some() { texts.common_cancel } else { texts.common_close };
        let cancel = YuragiButton::new(words, YuragiButtonVariant::Text);
        (starts, cancel.show(ui).clicked())
    });
    if starts {
        desk.want();
    } else if cancels || left {
        desk.is_open = false;
    }
}

const fn name(quality: VideoQuality, texts: &YuragiTexts) -> [&'static str; 2] {
    match quality {
        VideoQuality::Light => [texts.video_light, texts.video_light_hint],
        VideoQuality::Good => [texts.video_good, texts.video_good_hint],
        VideoQuality::Best => [texts.video_best, texts.video_best_hint],
    }
}
