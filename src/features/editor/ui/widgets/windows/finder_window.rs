use std::sync::Arc;

use egui::{
    Align2, Area, Context, Frame, Id, Key, Modal, Modifiers, Rect, ScrollArea, Stroke, Ui, vec2,
};

use super::super::super::super::data::models::Diagram;
use super::super::super::state::{Adding, EditorState, Finding, LibraryState};
use super::super::drawing::canvas_overlay::{object_content, picture};
use super::super::names::action_looks::action_icon;
use super::finder_items::{Found, FoundGroup, find, made, where_it_is};
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiTheme, YuragiTypography,
};
use crate::core::widgets::YuragiScroll;
use crate::core::widgets::{YuragiMenuRow, YuragiText, YuragiTextField};

/// Finds any action, figure or page by its name, without leaving the keyboard.
pub struct FinderWindow;

impl FinderWindow {
    pub fn show(
        ctx: &Context,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &LibraryState,
    ) {
        let Some(words) = state.finder().map(|finder| finder.words.clone()) else { return };
        let groups = find(texts, state, library, &words);
        let colors = YuragiColors::of(ctx);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.border))
            .corner_radius(YuragiRadius::PANEL)
            .inner_margin(YuragiSpacing::GAP_16);
        let window = ctx.content_rect();
        let width = YuragiSizes::FINDER.min(window.width() - 2.0 * YuragiSpacing::GAP_32);
        let id = Id::unique("yuragi_finder");
        // Always from the same place, so the field does not jump with each letter.
        let top = vec2(0.0, YuragiSpacing::GAP_32);
        let area = Area::new(id).anchor(Align2::CENTER_TOP, top).default_width(width);
        let area = area.order(egui::Order::Foreground);
        let modal = Modal::new(id).area(area).frame(frame).show(ctx, |ui| {
            ui.set_width(width);
            content(ui, texts, state, library, &groups)
        });
        if modal.should_close() {
            state.close_finder();
        } else if let Some(chosen) = modal.inner {
            state.close_finder();
            go(ctx, texts, state, library, chosen);
        }
    }
}

fn content(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    library: &LibraryState,
    groups: &[FoundGroup],
) -> Option<Finding> {
    let finder = state.finder_mut()?;
    let field = YuragiTextField::new(texts.finder_words).show(ui, &mut finder.words);
    if std::mem::take(&mut finder.is_new) {
        field.request_focus();
    }
    let first = groups.iter().flat_map(|group| &group.all).find(|one| one.is_ready);
    let by_enter = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    if by_enter && first.is_none() {
        field.request_focus();
    }
    let mut chosen = first.filter(|_| by_enter).map(|one| one.what);
    let goes_down = field.has_focus()
        && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::ArrowDown));
    ui.add_space(YuragiSpacing::GAP_4);
    let muted = YuragiColors::of(ui.ctx()).muted;
    if groups.iter().all(|group| group.all.is_empty()) {
        YuragiText::body(texts.finder_none).color(muted).show(ui);
        return chosen;
    }
    let below = ui.ctx().content_rect().bottom() - ui.cursor().top() - 2.0 * YuragiSpacing::GAP_32;
    let tall = YuragiSizes::FINDER_TALL.min(below);
    // The window keeps its size of before, which can be short for these ones.
    YuragiScroll::show(
        ScrollArea::vertical().max_height(tall).min_scrolled_height(tall),
        ui,
        |ui| {
            // Room for the focus ring, which the edge would cut.
            Frame::new().inner_margin(YuragiSpacing::GAP_4).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_4;
                let mut is_left = true;
                for group in groups.iter().filter(|group| !group.all.is_empty()) {
                    let title = YuragiText::new(group.title, YuragiTypography::CAPTION);
                    title.color(muted).show(ui);
                    // A letter like j goes down to where the ring is.
                    ui.add_space(YuragiSpacing::GAP_4);
                    for one in &group.all {
                        let is_first = is_left && one.is_ready;
                        let row = ui.push_id(format!("{:?}", one.what), |ui| {
                            row(ui, texts, library, one, is_first)
                        });
                        if is_first && goes_down {
                            row.inner.request_focus();
                        }
                        if row.inner.clicked() {
                            chosen = Some(one.what);
                        }
                        is_left &= !is_first;
                    }
                    ui.add_space(YuragiSpacing::GAP_4);
                }
            });
        },
    );
    chosen
}

fn row(
    ui: &mut Ui,
    texts: &YuragiTexts,
    library: &LibraryState,
    one: &Found,
    is_first: bool,
) -> egui::Response {
    let ctx = ui.ctx().clone();
    let keys = match one.what {
        Finding::Act(action) => YuragiKeys::words(&ctx, &YuragiKeys::now(&ctx, action)),
        Finding::Add(adding) => where_it_is(adding, texts).to_owned(),
        _ => String::new(),
    };
    let row = YuragiMenuRow::new(&one.name).note(&keys).first(is_first).enabled(one.is_ready);
    match one.what {
        Finding::Act(action) => row.icon(action_icon(action)).show(ui),
        Finding::Page(_) => row.icon(YuragiIcons::PAGES).show(ui),
        Finding::See(_) => row.icon(YuragiIcons::FIT).show(ui),
        Finding::Add(adding) => {
            let paint = |ui: &Ui, place: Rect| sample(ui, place, adding, texts, library);
            row.picture(&paint).show(ui)
        }
    }
}

/// What it will be, small. Each one is made only once.
fn sample(ui: &Ui, place: Rect, adding: Adding, texts: &YuragiTexts, library: &LibraryState) {
    let id = Id::unique(("yuragi_found", format!("{:?}", adding)));
    let kept = ui.data(|data| data.get_temp::<Arc<Diagram>>(id));
    let content = kept.or_else(|| {
        let new = Arc::new(object_content(&made(ui.ctx(), adding, texts, library)?));
        // The widgets of the person change.
        if !matches!(adding, Adding::Widget(_)) {
            ui.data_mut(|data| data.insert_temp(id, Arc::clone(&new)));
        }
        Some(new)
    });
    if let Some(content) = content {
        picture(ui.painter(), &content, place, YuragiTheme::current(ui.ctx()));
    }
}

fn go(
    ctx: &Context,
    texts: &YuragiTexts,
    state: &mut EditorState,
    library: &LibraryState,
    chosen: Finding,
) {
    state.remember(chosen);
    match chosen {
        Finding::Act(action) => YuragiKeys::ask(ctx, action),
        Finding::Page(page) => state.turn_to(page),
        Finding::See(id) => state.see(id),
        Finding::Add(adding) => {
            if let Some(object) = made(ctx, adding, texts, library) {
                state.add_in_view(&object);
            }
        }
    }
}

/// The keys that open it.
pub fn keys_of_finder(ctx: &Context) -> String {
    YuragiKeys::words(ctx, &YuragiKeys::now(ctx, YuragiAction::Find))
}
