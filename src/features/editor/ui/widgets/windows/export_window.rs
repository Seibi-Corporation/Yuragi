use egui::{Context, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, vec2};

use super::super::super::super::data::models::Diagram;
use super::super::super::state::{EditorState, ExportDesk, ExportKind, ExportOrder, ExportPart};
use super::super::cameras::darkroom::Darkroom;
use super::super::cameras::film_camera::FilmOrder;
use super::super::drawing::canvas_overlay::picture_with_words;
use super::super::motion::film_panel::clock;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTheme,
    YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiCheck, YuragiChoice, YuragiChoiceGroup, YuragiModal,
    YuragiText, YuragiToast, YuragiTone,
};

/// How the drawing goes out of the app: as what, how much of it and how large.
pub struct ExportWindow;

/// What the person did.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Save,
    Copy,
    Close,
}

/// What there is to choose from.
#[derive(Clone, Copy)]
struct Offer {
    has_selection: bool,
    has_pages: bool,
}

impl ExportWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState, place: Rect) {
        let desk = &mut state.exporting;
        desk.go_on(ctx);
        if let Some(copied) = desk.copied() {
            let (message, tone) = match copied {
                Ok(()) => (texts.export_copied, YuragiTone::Success),
                Err(failure) => (failure.message(texts), YuragiTone::Error),
            };
            if YuragiToast::new(message, tone, texts.common_close).show(ctx, place).is_some() {
                desk.forget();
            }
        }
        if desk.is_open {
            order(ctx, texts, state);
        }
    }
}

fn order(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState) {
    let name = state.exporting.name.clone();
    let pages = state.exported(name.as_deref().unwrap_or(texts.export_name));
    let is_empty = pages.iter().all(|(_, page)| page.shapes().is_empty());
    let is_own = state.exporting.template().is_none();
    let offer = Offer {
        has_selection: is_own && state.selected_shapes().next().is_some(),
        has_pages: is_own && state.diagram().pages().len() > 1,
    };
    let desk = &mut state.exporting;
    let content = |ui: &mut Ui| {
        YuragiText::new(texts.export_title, YuragiTypography::TITLE_2).show(ui);
        ui.add_space(YuragiSpacing::GAP_8);
        // The first one that has something.
        match pages.iter().find(|(_, page)| !page.shapes().is_empty()) {
            Some((name, page)) => {
                let is_clear =
                    desk.is_clear && !matches!(desk.kind, ExportKind::Gif | ExportKind::Web);
                preview(ui, texts, name, page, is_clear);
                fields(ui, texts, desk, page, offer);
            }
            None => {
                let muted = YuragiColors::of(ui.ctx()).muted;
                YuragiText::body(texts.export_empty).color(muted).show(ui);
            }
        }
    };
    let (answer, left) = YuragiModal::show(ctx, YuragiSizes::DIALOG, content, |ui| {
        let mut answer = None;
        for (label, variant, value) in [
            (texts.video_start, YuragiButtonVariant::Primary, Answer::Save),
            (texts.export_copy, YuragiButtonVariant::Secondary, Answer::Copy),
            (texts.common_close, YuragiButtonVariant::Text, Answer::Close),
        ] {
            let is_enabled = value == Answer::Close || !is_empty;
            if YuragiButton::new(label, variant).enabled(is_enabled).show(ui).clicked() {
                answer = Some(value);
            }
        }
        answer
    });
    let (ids, first) = state.exported_ids();
    let desk = &mut state.exporting;
    match answer.or_else(|| left.then_some(Answer::Close)) {
        Some(Answer::Save) => {
            let (kind, size, is_clear) = (desk.kind, desk.size(), desk.is_clear);
            let order = ExportOrder { kind, pages, size, is_clear, ids, first };
            desk.want(order);
        }
        Some(Answer::Copy) => {
            let is_png = desk.kind == ExportKind::Png;
            let size = if is_png { desk.size() } else { YuragiSizes::PICTURE_SCALES[1] };
            let kind = ExportKind::Png;
            desk.want_copy(ExportOrder { kind, pages, size, is_clear: desk.is_clear, ids, first });
        }
        Some(Answer::Close) => desk.close(),
        None => {}
    }
}

/// The drawing as it goes out, on its own background.
fn preview(ui: &mut Ui, texts: &YuragiTexts, name: &str, page: &Diagram, is_clear: bool) {
    // In a short window it leaves the room to what there is to choose.
    let tall = YuragiSizes::EXPORT_PREVIEW.min(ui.ctx().content_rect().height() * 0.5 * 0.5);
    let size = vec2(ui.available_width(), tall);
    let (area, response) = ui.allocate_exact_size(size, Sense::hover());
    let told = texts.export_preview(name);
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &told));
    let ctx = ui.ctx().clone();
    let border = Stroke::new(YuragiBorders::THIN, YuragiColors::of(&ctx).border);
    page.background.color.scope(&ctx, || {
        let painter = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
        if is_clear {
            squares(&painter, area);
        } else {
            let background = YuragiColors::of(&ctx).background;
            painter.rect_filled(area, YuragiRadius::CONTROL, background);
        }
        let bounds = page.bounds().map_or(Vec2::splat(1.0), |bounds| bounds.size());
        let room = area.shrink(YuragiSpacing::GAP_16).size();
        // As it is, or smaller when it does not fit.
        let size = bounds * (room / bounds.max(Vec2::splat(1.0))).min_elem().min(1.0);
        let place = Rect::from_center_size(area.center(), size);
        let theme = YuragiTheme::current(&ctx);
        Darkroom::show(&ctx, || picture_with_words(&painter, page, place, theme));
    });
    ui.painter().rect_stroke(area, YuragiRadius::CONTROL, border, StrokeKind::Inside);
    ui.add_space(YuragiSpacing::GAP_8);
}

/// What every program paints where there is nothing.
fn squares(painter: &egui::Painter, area: Rect) {
    let colors = YuragiColors::of(painter.ctx());
    painter.rect_filled(area, YuragiRadius::CONTROL, colors.background);
    let side = YuragiSpacing::GAP_12;
    let (columns, rows) = ((area.width() / side) as u32, (area.height() / side) as u32);
    for (row, column) in (0..=rows).flat_map(|row| (0..=columns).map(move |one| (row, one))) {
        if (row + column) % 2 == 0 {
            let at = area.min + vec2(column as f32, row as f32) * side;
            let square = Rect::from_min_size(at, Vec2::splat(side)).intersect(area);
            painter.rect_filled(square, 0.0, colors.grid.gamma_multiply(0.5));
        }
    }
}

fn fields(ui: &mut Ui, texts: &YuragiTexts, desk: &mut ExportDesk, page: &Diagram, offer: Offer) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    let kinds =
        ExportKind::ALL.map(|kind| YuragiChoice { value: kind, label: about(kind, texts)[0] });
    if let Some(kind) = YuragiChoiceGroup::new(texts.export_kind, &kinds).show(ui, desk.kind) {
        desk.kind = kind;
    }
    YuragiText::body(about(desk.kind, texts)[1]).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_8);
    parts(ui, texts, desk, offer);
    if desk.kind.sizes().is_some() {
        let names = [texts.export_small, texts.export_middle, texts.export_large];
        let sizes: Vec<_> =
            (0..).zip(names).map(|(value, label)| YuragiChoice { value, label }).collect();
        if let Some(size) =
            YuragiChoiceGroup::new(texts.export_size, &sizes).show(ui, desk.chosen_size)
        {
            desk.chosen_size = size;
        }
        let words = measured(texts, desk, page);
        YuragiText::new(&words, YuragiTypography::CAPTION).color(muted).show(ui);
        ui.add_space(YuragiSpacing::GAP_8);
    }
    // In an animation it would leave a trace.
    if !matches!(desk.kind, ExportKind::Gif | ExportKind::Web)
        && YuragiCheck::new(texts.export_clear, desk.is_clear).show(ui).clicked()
    {
        desk.is_clear = !desk.is_clear;
    }
}

fn parts(ui: &mut Ui, texts: &YuragiTexts, desk: &mut ExportDesk, offer: Offer) {
    // Only these have room for more than one.
    let has_book = offer.has_pages && matches!(desk.kind, ExportKind::Pdf | ExportKind::Web);
    if desk.part == ExportPart::Book && !has_book {
        desk.part = ExportPart::Page;
    }
    let all = [
        (true, ExportPart::Page, texts.export_page),
        (offer.has_selection, ExportPart::Selection, texts.export_selection),
        (has_book, ExportPart::Book, texts.export_book),
    ];
    let parts = all.into_iter().filter(|(is_here, ..)| *is_here);
    let parts: Vec<_> = parts.map(|(_, value, label)| YuragiChoice { value, label }).collect();
    if parts.len() < 2 {
        return;
    }
    if let Some(part) = YuragiChoiceGroup::new(texts.export_part, &parts).show(ui, desk.part) {
        desk.part = part;
    }
    ui.add_space(YuragiSpacing::GAP_8);
}

/// How large it will be, and how long when it moves.
fn measured(texts: &YuragiTexts, desk: &ExportDesk, page: &Diagram) -> String {
    let bounds = page.bounds().map_or(Vec2::ZERO, |bounds| bounds.size());
    if desk.kind == ExportKind::Gif {
        let size = FilmOrder::gif_size(bounds, desk.size()).0;
        let pixels = texts.export_pixels(&size.width.to_string(), &size.height.to_string());
        return [pixels, texts.video_lasts(&clock(FilmOrder::alive(page.clone()).film().seconds))]
            .join("\n");
    }
    let size = bounds + Vec2::splat(2.0 * YuragiSizes::EXPORT_MARGIN);
    let size = size * desk.size().min(YuragiSizes::EXPORT_MOST / size.max_elem());
    texts.export_pixels(&size.x.round().to_string(), &size.y.round().to_string())
}

const fn about(kind: ExportKind, texts: &YuragiTexts) -> [&'static str; 2] {
    match kind {
        ExportKind::Png => [texts.export_png, texts.export_png_hint],
        ExportKind::Svg => [texts.export_svg, texts.export_svg_hint],
        ExportKind::Pdf => [texts.export_pdf, texts.export_pdf_hint],
        ExportKind::Gif => [texts.export_gif, texts.export_gif_hint],
        ExportKind::Web => [texts.export_web, texts.export_web_hint],
    }
}
