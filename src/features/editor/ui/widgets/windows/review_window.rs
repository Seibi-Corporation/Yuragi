use egui::{
    Align2, Area, Context, Frame, Id, Order, Rect, Response, Role, ScrollArea, Stroke, Ui,
    WidgetInfo, vec2,
};

use super::super::super::super::data::models::{Diagram, Shape};
use super::super::super::super::data::services::{Finding, FindingKind, sections_height};
use super::super::super::state::EditorState;
use super::super::drawing::canvas_text::lay_out;
use super::super::names::editor_names::shape_name;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiIcons, YuragiRadius, YuragiSizes,
    YuragiSpacing, YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiIconButton, YuragiText};

/// What could be better in the diagram, beside it: to press one goes there.
pub struct ReviewWindow;

impl ReviewWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState, view: Rect) {
        if state.reviewer.is_none() {
            return;
        }
        let theme = state.diagram().background.theme(YuragiTheme::current(ctx));
        let measure = ctx.clone();
        state.review(theme, move |shape| height(&measure, shape));
        let colors = YuragiColors::of(ctx);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.border))
            .corner_radius(YuragiRadius::PANEL)
            .inner_margin(YuragiSpacing::GAP_12);
        let gap = YuragiSpacing::GAP_12;
        let width = YuragiSizes::SEEK.min(view.width() - 2.0 * (gap + gap));
        let tall = (view.height() - 2.0 * (gap + gap)).max(YuragiSizes::CONTROL);
        let area = Area::new(Id::unique("yuragi_review")).order(Order::Middle).constrain_to(view);
        let corner = view.left_top() + vec2(gap, gap);
        area.pivot(Align2::LEFT_TOP).fixed_pos(corner).show(ctx, |ui| {
            frame.show(ui, |ui| {
                ui.set_width(width);
                ui.set_max_height(tall.min(YuragiSizes::REVIEW));
                content(ui, texts, state);
            });
        });
    }
}

/// How tall a figure has to be for its words.
fn height(ctx: &Context, shape: &Shape) -> f32 {
    sections_height(shape).unwrap_or_else(|| {
        let painter = ctx.debug_painter();
        let words = lay_out(&painter, shape, &shape.text, 1.0);
        words.size().y + 2.0 * YuragiCanvas::TEXT_LEAST_ROOM
    })
}

fn content(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let findings = state.reviewer.as_ref().map(|one| one.findings.clone()).unwrap_or_default();
    let muted = YuragiColors::of(ui.ctx()).muted;
    ui.horizontal(|ui| {
        YuragiText::new(texts.review_title, YuragiTypography::TITLE_3).show(ui);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let close = YuragiIconButton::new(YuragiIcons::CLOSE, texts.common_close);
            if close.show(ui).clicked() {
                state.reviewer = None;
            }
        });
    });
    if findings.is_empty() {
        YuragiText::body(texts.review_fine).color(muted).show(ui);
        return;
    }
    let count = texts.review_count(&findings.len().to_string());
    YuragiText::new(&count, YuragiTypography::CAPTION).color(muted).show(ui);
    let fixable = findings.iter().filter(|one| one.kind.has_fix()).count();
    let measure = ui.ctx().clone();
    if fixable > 1 {
        let all = YuragiButton::new(texts.review_fix_all, YuragiButtonVariant::Secondary);
        if all.show(ui).clicked() {
            state.fix_findings(&findings, |shape| height(&measure, shape));
        }
    }
    ui.add_space(YuragiSpacing::GAP_4);
    let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
    ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
        inset.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_12;
            for finding in &findings {
                row(ui, texts, state, finding);
            }
        });
    });
}

fn row(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, finding: &Finding) {
    let said = words(state.diagram(), texts, finding);
    YuragiText::body(&said).show(ui);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_12;
        // Each one says what it is of, for who goes from button to button.
        let go = YuragiButton::new(texts.review_go, YuragiButtonVariant::Secondary).compact();
        if named(go.show(ui), texts.review_go, &said).clicked() {
            state.show_finding(finding);
        }
        if finding.kind.has_fix() {
            let fix = YuragiButton::new(texts.review_fix, YuragiButtonVariant::Secondary);
            if named(fix.compact().show(ui), texts.review_fix, &said).clicked() {
                let measure = ui.ctx().clone();
                state.fix_findings(std::slice::from_ref(finding), |one| height(&measure, one));
            }
        }
    });
}

fn named(response: Response, label: &str, said: &str) -> Response {
    let name = [label, said].join(": ");
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    response
}

fn words(diagram: &Diagram, texts: &YuragiTexts, finding: &Finding) -> String {
    let name = |place: usize| {
        let shape = finding.ids.get(place).and_then(|id| diagram.shape(*id));
        shape.map(|shape| shape_name(shape, texts)).unwrap_or_default()
    };
    match finding.kind {
        FindingKind::Cut => texts.review_cut(&name(0)),
        FindingKind::Hidden => texts.review_hidden(&name(0), &name(1)),
        FindingKind::Overlap => texts.review_overlap(&name(0), &name(1)),
        FindingKind::Faint => texts.review_faint(&name(0)),
        FindingKind::Loose => texts.review_loose(&name(0)),
        FindingKind::Empty => texts.review_empty(&name(0)),
        FindingKind::Lost => texts.review_lost(&name(0)),
    }
}
