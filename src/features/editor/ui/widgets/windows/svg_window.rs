use egui::{Context, Key, Modifiers, Rect, Sense, Ui, vec2};

use super::super::super::super::data::services::SvgProblem;
use super::super::super::state::{EditorState, SvgEditing};
use super::super::drawing::canvas_overlay::picture;
use super::two_sides::two_sides;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiSizes, YuragiSpacing, YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiCodeField, YuragiModal, YuragiNotice, YuragiText,
    YuragiTone, YuragiView,
};

/// The code of some figures at one side, and at the other how they are.
pub struct SvgWindow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Use,
    Copy,
    Leave,
}

impl SvgWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState) {
        let Some(open) = state.svg_mut() else { return };
        open.go_on();
        let (is_ready, has_figures) = (open.is_ready(), open.has_figures());
        // Enter is a new line here, and with Ctrl it is done.
        let is_done = ctx.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::Enter));
        let content = |ui: &mut Ui| {
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::new(texts.svg_title, YuragiTypography::TITLE_2).show(ui);
            YuragiText::body(texts.svg_hint).color(muted).show(ui);
            ui.add_space(YuragiSpacing::GAP_8);
            two_sides(ui, texts, open, [writing, seeing]);
        };
        let usual = if has_figures { texts.svg_change } else { texts.svg_use };
        let (answer, left) = YuragiModal::show(ctx, YuragiSizes::FROM_TEXT, content, |ui| {
            let mut answer = None;
            for (label, variant, is_enabled, value) in [
                (usual, YuragiButtonVariant::Primary, is_ready, Answer::Use),
                (texts.svg_copy, YuragiButtonVariant::Secondary, is_ready, Answer::Copy),
                (texts.common_cancel, YuragiButtonVariant::Text, true, Answer::Leave),
            ] {
                if YuragiButton::new(label, variant).enabled(is_enabled).show(ui).clicked() {
                    answer = Some(value);
                }
            }
            answer
        });
        match answer.or_else(|| (is_done && is_ready).then_some(Answer::Use)) {
            Some(Answer::Use) => state.use_svg(),
            Some(Answer::Copy) => {
                let text = state.svg().map(|open| open.text.clone());
                ctx.copy_text(text.unwrap_or_default());
            }
            Some(Answer::Leave) => state.close_svg(),
            None if left => state.close_svg(),
            None => {}
        }
    }
}

fn writing(ui: &mut Ui, texts: &YuragiTexts, open: &mut SvgEditing, height: f32) {
    let field = YuragiCodeField::new(texts.svg_text, height);
    let field = if std::mem::take(&mut open.is_new) { field.with_focus() } else { field };
    if field.show(ui, &mut open.text) {
        ui.ctx().request_repaint();
    }
    ui.add_space(YuragiSpacing::GAP_4);
    if let Some(problem) = open.problem() {
        let said = match problem {
            SvgProblem::Line(line) => texts.svg_problem_line(&line.to_string()),
            SvgProblem::NoSize => texts.svg_problem_size.to_owned(),
            SvgProblem::Empty => texts.svg_problem_empty.to_owned(),
            SvgProblem::TooMuch => texts.svg_problem_much.to_owned(),
        };
        YuragiNotice::new(&said, YuragiTone::Warning).show(ui);
    }
}

fn seeing(ui: &mut Ui, texts: &YuragiTexts, open: &mut SvgEditing, height: f32) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.svg_seen, YuragiTypography::CAPTION).color(muted).show(ui);
    let count = open.drawing().shapes().len().to_string();
    let about = texts.svg_count(&count);
    let size = vec2(ui.available_width(), height);
    YuragiView::new("svg", &about).show(ui, size, |ui| {
        if open.problem().is_some() {
            // The last one that was right, while this one is half written.
            ui.multiply_opacity(YuragiCanvas::STALE);
        }
        let Some(bounds) = open.drawing().bounds() else { return };
        // As large as it fits, and no larger than it is worth.
        let room = ui.available_size();
        let most = YuragiCanvas::SVG_GROWS;
        let fits = (room / bounds.size().max(vec2(1.0, 1.0))).min_elem().min(most);
        let place = YuragiView::middle(ui, bounds.size() * fits);
        ui.allocate_rect(Rect::from_center_size(place.center(), place.size()), Sense::hover());
        picture(ui.painter(), open.drawing(), place, YuragiTheme::current(ui.ctx()));
    });
    ui.add_space(YuragiSpacing::GAP_4);
    YuragiText::new(&about, YuragiTypography::CAPTION).color(muted).show(ui);
}
