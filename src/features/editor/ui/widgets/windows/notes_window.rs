use egui::{CentralPanel, Context, Frame, ScrollArea, Ui, ViewportBuilder, ViewportId};

use super::super::super::state::EditorState;
use super::super::motion::film_panel::{clock, times};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBrand, YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::YuragiScroll;
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiText};

/// What who presents reads, in a window of its own: it goes to another screen,
/// and nobody else sees it.
pub struct NotesWindow;

impl NotesWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState) {
        if !state.ink.has_notes {
            return;
        }
        let builder = ViewportBuilder::default()
            .with_title(YuragiBrand::window_title(Some(texts.beats_notes)))
            .with_inner_size(YuragiSizes::NOTES);
        let id = ViewportId::from_hash_of("yuragi_notes");
        let is_left = ctx.show_viewport_immediate(id, builder, |ui, _| {
            let colors = YuragiColors::of(ui.ctx());
            let frame = Frame::new().fill(colors.surface).inner_margin(YuragiSpacing::GAP_16);
            CentralPanel::default().frame(frame).show(ui, |ui| content(ui, texts, state));
            ui.input(|input| input.viewport().close_requested())
        });
        if is_left {
            state.ink.has_notes = false;
        }
    }
}

fn content(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    let now = ui.input(|input| input.time);
    let since = *state.ink.since.get_or_insert(now);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_16;
        let passed = clock((now - since) as f32);
        // Without its hundredths, which only would make one nervous.
        let passed = passed.split('.').next().unwrap_or_default();
        YuragiText::new(passed, YuragiTypography::TITLE_2).show(ui);
        times(ui, texts, state);
    });
    ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
    ui.add_space(YuragiSpacing::GAP_8);
    let time = state.reel.time;
    let film = state.diagram().film();
    let note = film.beat_at(time).map(|beat| beat.note.trim().to_owned()).unwrap_or_default();
    let next = film.next_beat(time).map(|beat| {
        let words = if beat.words.trim().is_empty() { &beat.note } else { &beat.words };
        words.trim().to_owned()
    });
    let room = ui.available_height() - YuragiSizes::CONTROL * 2.0 - YuragiSpacing::GAP_32;
    YuragiScroll::show(ScrollArea::vertical().max_height(room).auto_shrink(false), ui, |ui| {
        if note.is_empty() {
            YuragiText::body(texts.beats_no_note).color(muted).show(ui);
        } else {
            YuragiText::new(&note, YuragiTypography::TITLE_3).show(ui);
        }
    });
    if let Some(next) = next.filter(|next| !next.is_empty()) {
        let words = texts.beats_next(&next);
        YuragiText::new(&words, YuragiTypography::LABEL).color(muted).truncated().show(ui);
    }
    ui.add_space(YuragiSpacing::GAP_8);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        let next = YuragiButton::new(texts.studio_next, YuragiButtonVariant::Primary);
        if next.icon(YuragiIcons::ARROW).show(ui).clicked() {
            state.go_next();
        }
        let back = YuragiButton::new(texts.studio_back, YuragiButtonVariant::Secondary);
        if back.icon(YuragiIcons::BACK).show(ui).clicked() {
            state.go_back();
        }
    });
}
