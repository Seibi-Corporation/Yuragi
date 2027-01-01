use egui::{Context, Ui};

use super::super::super::state::{RecordDesk, RecordPart, Voicing};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::video::VideoQuality;
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiCheck, YuragiChoice, YuragiChoiceGroup, YuragiModal,
    YuragiSelect, YuragiText,
};

/// How the recording is wanted: who speaks, what is seen and how good.
pub struct RecordWindow;

impl RecordWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, desk: &mut RecordDesk) {
        if !desk.is_open {
            return;
        }
        let content = |ui: &mut Ui| {
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::new(texts.record_title, YuragiTypography::TITLE_2).show(ui);
            YuragiText::body(texts.record_hint).color(muted).show(ui);
            ui.add_space(YuragiSpacing::GAP_12);
            fields(ui, texts, desk);
        };
        let ((starts, cancels), left) =
            YuragiModal::show(ctx, YuragiSizes::DIALOG, content, |ui| {
                let start = YuragiButton::new(texts.video_start, YuragiButtonVariant::Primary);
                let starts = start.show(ui).clicked();
                let cancel = YuragiButton::new(texts.common_cancel, YuragiButtonVariant::Text);
                (starts, cancel.show(ui).clicked())
            });
        if starts {
            desk.want();
        } else if cancels || left {
            desk.is_open = false;
        }
    }
}

fn fields(ui: &mut Ui, texts: &YuragiTexts, desk: &mut RecordDesk) {
    let first =
        [(Voicing::Nobody, texts.record_voice_none), (Voicing::Usual, texts.record_voice_usual)];
    let named = desk.names.iter().enumerate();
    let named = named.map(|(index, name)| (Voicing::Named(index), name.as_str()));
    let voices = first.into_iter().chain(named);
    let voices: Vec<_> = voices.map(|(value, label)| YuragiChoice { value, label }).collect();
    let voice = YuragiSelect::new(texts.record_voice, &voices).show(ui, desk.voicing);
    if let Some(voice) = voice {
        desk.voicing = voice;
    }
    ui.add_space(YuragiSpacing::GAP_4);
    if YuragiCheck::new(texts.record_sound, desk.has_sound).show(ui).clicked() {
        desk.has_sound = !desk.has_sound;
    }
    ui.add_space(YuragiSpacing::GAP_12);
    let parts = [
        YuragiChoice { value: RecordPart::Window, label: texts.record_window },
        YuragiChoice { value: RecordPart::Canvas, label: texts.record_canvas },
    ];
    if let Some(part) = YuragiChoiceGroup::new(texts.record_part, &parts).show(ui, desk.part) {
        desk.part = part;
    }
    ui.add_space(YuragiSpacing::GAP_12);
    let qualities = [
        YuragiChoice { value: VideoQuality::Light, label: texts.video_light },
        YuragiChoice { value: VideoQuality::Good, label: texts.video_good },
        YuragiChoice { value: VideoQuality::Best, label: texts.video_best },
    ];
    let list = YuragiChoiceGroup::new(texts.video_quality, &qualities);
    if let Some(quality) = list.show(ui, desk.quality) {
        desk.quality = quality;
    }
}
