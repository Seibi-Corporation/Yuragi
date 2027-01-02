use egui::{Align2, Area, Context, Frame, Id, Key, Modifiers, Order, Rect, Stroke, Ui, vec2};

use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiIconButton, YuragiText, YuragiTextField,
};

/// Looks for words in all the pages, over a corner of the canvas: what is found
/// has to be seen.
pub struct SeekBar;

impl SeekBar {
    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState, view: Rect) {
        if state.seeker().is_none() {
            return;
        }
        state.seek();
        let colors = YuragiColors::of(ctx);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.border))
            .corner_radius(YuragiRadius::PANEL)
            .inner_margin(YuragiSpacing::GAP_12);
        let gap = YuragiSpacing::GAP_12;
        let width = YuragiSizes::SEEK.min(view.width() - 2.0 * (gap + gap)).max(0.0);
        let area = Area::new(Id::unique("yuragi_seek")).order(Order::Middle).constrain_to(view);
        let corner = view.right_top() + vec2(-gap, gap);
        area.pivot(Align2::RIGHT_TOP).fixed_pos(corner).show(ctx, |ui| {
            frame.show(ui, |ui| {
                ui.set_width(width);
                content(ui, texts, state);
            });
        });
    }
}

fn content(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let Some(seeker) = state.seeker_mut() else { return };
    let field = YuragiTextField::new(texts.seek_words).show(ui, &mut seeker.words);
    if std::mem::take(&mut seeker.is_new) {
        field.request_focus();
    }
    let with = YuragiTextField::new(texts.seek_with).show(ui, &mut seeker.with);
    let (count, number) = (seeker.count(), seeker.number());
    let said = match (seeker.words.trim().is_empty(), count, number) {
        (true, ..) => String::new(),
        (_, 0, _) => texts.seek_none.to_owned(),
        (_, _, None) => texts.seek_count(&count.to_string()),
        (_, _, Some(number)) => texts.seek_place(&number.to_string(), &count.to_string()),
    };
    // Enter goes on from the words, and the keyboard stays in them.
    let (enter, is_back) = ui.input(|input| (input.key_pressed(Key::Enter), input.modifiers.shift));
    if field.lost_focus() && enter {
        state.seek_next(is_back);
        field.request_focus();
    }
    if with.lost_focus() && enter {
        state.replace_one();
        with.request_focus();
    }
    let muted = YuragiColors::of(ui.ctx()).muted;
    ui.horizontal(|ui| {
        let has_some = count > 0;
        let button = |icon, label| YuragiIconButton::new(icon, label).enabled(has_some);
        if button(YuragiIcons::BACK, texts.seek_before).show(ui).clicked() {
            state.seek_next(true);
        }
        if button(YuragiIcons::ARROW, texts.seek_next).show(ui).clicked() {
            state.seek_next(false);
        }
        YuragiText::new(&said, YuragiTypography::CAPTION).color(muted).show(ui);
    });
    let mut closes = false;
    ui.horizontal_wrapped(|ui| {
        let button = |label, variant| YuragiButton::new(label, variant).compact();
        let second = YuragiButtonVariant::Secondary;
        if button(texts.seek_replace, second).enabled(count > 0).show(ui).clicked() {
            state.replace_one();
        }
        if button(texts.seek_replace_all, second).enabled(count > 0).show(ui).clicked() {
            state.replace_all();
        }
        closes = button(texts.common_close, YuragiButtonVariant::Text).show(ui).clicked();
    });
    // Escape from anywhere in the bar.
    let is_here = ui.ctx().memory(egui::Memory::focused).is_some_and(|id| {
        ui.ctx().read_response(id).is_some_and(|one| one.layer_id == ui.layer_id())
    });
    let left = (is_here || field.lost_focus() || with.lost_focus())
        && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    if closes || left {
        state.stop_seeking();
    }
}
