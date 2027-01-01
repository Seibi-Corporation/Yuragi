use egui::{Context, Key, Modifiers, Rect, Sense, Ui, vec2};

use super::super::super::super::data::services::MathProblem;
use super::super::super::state::{EditorState, MathEditing};
use super::super::drawing::canvas_overlay::picture;
use super::math_signs::MathSigns;
use super::two_sides::two_sides;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiSizes, YuragiSpacing, YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiCodeField, YuragiModal, YuragiNotice, YuragiText,
    YuragiTone, YuragiView,
};

/// A formula in LaTeX at one side, and at the other how it looks.
pub struct MathWindow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Use,
    Leave,
}

impl MathWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState) {
        let Some(open) = state.math_mut() else { return };
        open.go_on();
        let (is_ready, is_known) = (open.is_ready(), open.is_known());
        // Enter is a new line here, and with Ctrl it is done.
        let is_done = ctx.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::Enter));
        let content = |ui: &mut Ui| {
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::new(texts.math_title, YuragiTypography::TITLE_2).show(ui);
            YuragiText::body(texts.math_hint).color(muted).show(ui);
            ui.add_space(YuragiSpacing::GAP_8);
            two_sides(ui, texts, open, [writing, seeing]);
        };
        let usual = if is_known { texts.math_change } else { texts.math_insert };
        let (answer, left) = YuragiModal::show(ctx, YuragiSizes::FROM_TEXT, content, |ui| {
            let mut answer = None;
            for (label, variant, is_enabled, value) in [
                (usual, YuragiButtonVariant::Primary, is_ready, Answer::Use),
                (texts.common_cancel, YuragiButtonVariant::Text, true, Answer::Leave),
            ] {
                if YuragiButton::new(label, variant).enabled(is_enabled).show(ui).clicked() {
                    answer = Some(value);
                }
            }
            answer
        });
        match answer.or_else(|| (is_done && is_ready).then_some(Answer::Use)) {
            Some(Answer::Use) => state.use_math(),
            Some(Answer::Leave) => state.close_math(),
            None if left => state.close_math(),
            None => {}
        }
    }
}

fn writing(ui: &mut Ui, texts: &YuragiTexts, open: &mut MathEditing, height: f32) {
    let height = room(height);
    let field = YuragiCodeField::new(texts.math_text, height);
    let field = if std::mem::take(&mut open.is_new) { field.with_focus() } else { field };
    let mut is_changed = field.show(ui, &mut open.text);
    if let Some(problem) = open.problem() {
        ui.add_space(YuragiSpacing::GAP_4);
        YuragiNotice::new(&said(problem, texts), YuragiTone::Warning).show(ui);
    }
    if let Some(piece) = MathSigns::show(ui, texts) {
        YuragiCodeField::insert(ui.ctx(), texts.math_text, &mut open.text, piece);
        is_changed = true;
    }
    if is_changed {
        ui.ctx().request_repaint();
    }
}

/// Both sides are as tall, and under them go the buttons.
fn room(height: f32) -> f32 {
    (height * YuragiCanvas::MATH_FIELD).max(YuragiCanvas::MATH_FIELD_LEAST)
}

fn said(problem: &MathProblem, texts: &YuragiTexts) -> String {
    match problem {
        MathProblem::Unknown(name) => texts.math_unknown(name),
        MathProblem::Near(words) => texts.math_near(words),
        MathProblem::Open => texts.math_open.to_owned(),
        MathProblem::TooMuch => texts.math_much.to_owned(),
        MathProblem::Empty | MathProblem::Wrong => texts.math_wrong.to_owned(),
    }
}

fn seeing(ui: &mut Ui, texts: &YuragiTexts, open: &mut MathEditing, height: f32) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.math_seen, YuragiTypography::CAPTION).color(muted).show(ui);
    let size = vec2(ui.available_width(), room(height));
    YuragiView::new("math", texts.math_seen).show(ui, size, |ui| {
        if open.problem().is_some() {
            // The last one that was right, while this one is half written.
            ui.multiply_opacity(YuragiCanvas::STALE);
        }
        let Some(bounds) = open.drawing().bounds() else {
            ui.centered_and_justified(|ui| {
                YuragiText::body(texts.math_nothing).color(muted).show(ui);
            });
            return;
        };
        let fits = (ui.available_size() / bounds.size().max(vec2(1.0, 1.0))).min_elem().min(2.0);
        let place = YuragiView::middle(ui, bounds.size() * fits);
        ui.allocate_rect(Rect::from_center_size(place.center(), place.size()), Sense::hover());
        picture(ui.painter(), open.drawing(), place, YuragiTheme::current(ui.ctx()));
    });
    if let Some(text) = MathSigns::examples(ui, texts) {
        text.clone_into(&mut open.text);
        ui.ctx().request_repaint();
    }
}
