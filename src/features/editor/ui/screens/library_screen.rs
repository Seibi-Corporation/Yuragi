use egui::{Align, Layout, Rect, Sense, Ui, UiBuilder, pos2, vec2};

use super::super::state::{DocumentState, LibraryAction, LibraryPage, LibraryState, Wanted};
use super::super::widgets::{DocumentToast, LibraryDetail, LibraryGrid};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiLivingDrops,
    YuragiPage, YuragiText, YuragiTextField,
};

/// The widgets of a person: find them, try them, name them and share them.
pub struct LibraryScreen;

impl LibraryScreen {
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        page: &mut LibraryPage,
        library: &mut LibraryState,
        document: &mut DocumentState,
        settings: impl FnOnce(&mut Ui),
    ) -> Option<LibraryAction> {
        let view = ui.max_rect();
        let mut made = None;
        let leaves = YuragiPage::show(ui, "library", |ui| {
            let back = ui.horizontal(|ui| {
                let back = YuragiButton::new(texts.common_back, YuragiButtonVariant::Text);
                let back = back.icon(YuragiIcons::BACK).show(ui);
                ui.with_layout(Layout::right_to_left(Align::Center), settings);
                back
            });
            ui.add_space(YuragiSpacing::GAP_8);
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::new(texts.library_title, YuragiTypography::TITLE_1).show(ui);
            YuragiText::body(texts.library_intro).color(muted).show(ui);
            ui.add_space(YuragiSpacing::GAP_16);
            let shown = library.found(&page.search, page.group.as_deref());
            let is_empty = library.widgets().is_empty();
            match tools(ui, texts, page, document, is_empty, shown.len()) {
                Some(Tool::New) => made = Some(LibraryAction::New),
                Some(Tool::Examples) => library.bring_examples(texts),
                None => {}
            }
            groups(ui, texts, page, library);
            ui.add_space(YuragiSpacing::GAP_16);
            if shown.is_empty() {
                nothing(ui, texts, page, library);
            } else if let Some(index) = LibraryGrid::show(ui, texts, page, library, &shown)
                && let Some(widget) = library.widgets().get(index)
            {
                page.open(index, widget);
            }
            back.inner.clicked()
        });
        DocumentToast::show(ui.ctx(), texts, document, library, view);
        let used = LibraryDetail::show(ui.ctx(), texts, page, library);
        used.or(made).or_else(|| leaves.then_some(LibraryAction::Leave))
    }
}

/// What a person asks for with the buttons of the page.
#[derive(Clone, Copy)]
enum Tool {
    New,
    Examples,
}

/// The search, and the files to bring and to share.
fn tools(
    ui: &mut Ui,
    texts: &YuragiTexts,
    page: &mut LibraryPage,
    document: &mut DocumentState,
    is_empty: bool,
    count: usize,
) -> Option<Tool> {
    let mut asked = None;
    let search = |ui: &mut Ui, page: &mut LibraryPage| {
        if !is_empty {
            ui.set_max_width(YuragiSizes::SEARCH.min(ui.available_width()));
            YuragiTextField::new(texts.library_search).show(ui, &mut page.search);
        }
    };
    let mut buttons = |ui: &mut Ui| {
        let new = YuragiButton::new(texts.library_new, YuragiButtonVariant::Primary);
        if new.icon(YuragiIcons::PLUS).show(ui).clicked() {
            asked = Some(Tool::New);
        }
        let bring = YuragiButton::new(texts.library_bring, YuragiButtonVariant::Secondary);
        if bring.icon(YuragiIcons::OPEN).show(ui).clicked() {
            document.ask(ui.ctx(), Wanted::BringWidgets, "");
        }
        let examples = YuragiButton::new(texts.library_examples, YuragiButtonVariant::Secondary);
        if examples.icon(YuragiIcons::LIBRARY).show(ui).clicked() {
            asked = Some(Tool::Examples);
        }
        if count > 0 {
            let label = texts.library_share(&count.to_string());
            let share = YuragiButton::new(&label, YuragiButtonVariant::Secondary);
            if share.icon(YuragiIcons::SAVE).show(ui).clicked() {
                document.ask(ui.ctx(), Wanted::ShareWidgets, texts.library_share_name);
            }
        }
    };
    if is_empty || ui.available_width() < YuragiSizes::SEARCH_LINE {
        ui.scope(|ui| search(ui, page));
        ui.horizontal_wrapped(buttons);
        return asked;
    }
    // The buttons stand on the same line as the field, under its name.
    let start = ui.cursor().min;
    let field = ui.scope(|ui| search(ui, page)).response.rect;
    let corner = field.right_bottom() + vec2(YuragiSpacing::GAP_8, -YuragiSizes::CONTROL);
    let row = Rect::from_min_max(corner, pos2(start.x + ui.available_width(), field.bottom()));
    let layout = Layout::left_to_right(Align::Center);
    buttons(&mut ui.new_child(UiBuilder::new().max_rect(row).layout(layout)));
    asked
}

/// One option for each group, and one for all.
fn groups(ui: &mut Ui, texts: &YuragiTexts, page: &mut LibraryPage, library: &LibraryState) {
    let groups = library.groups();
    if groups.is_empty() {
        return;
    }
    ui.add_space(YuragiSpacing::GAP_8);
    let all = YuragiChoice { value: None, label: texts.library_all };
    let each =
        groups.iter().map(|group| YuragiChoice { value: Some(group.as_str()), label: group });
    let choices: Vec<_> = std::iter::once(all).chain(each).collect();
    let chosen = page.group.clone();
    let list = YuragiChoiceGroup::new(texts.library_groups, &choices);
    if let Some(group) = list.show(ui, chosen.as_deref()) {
        page.group = group.map(str::to_owned);
    }
}

fn nothing(ui: &mut Ui, texts: &YuragiTexts, page: &LibraryPage, library: &LibraryState) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    if library.widgets().is_empty() {
        YuragiText::new(texts.library_empty, YuragiTypography::TITLE_3).show(ui);
        YuragiText::body(texts.library_empty_hint).color(muted).show(ui);
        ui.add_space(YuragiSpacing::GAP_24);
        let size = vec2(ui.available_width(), YuragiSizes::LIBRARY_PREVIEW);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        YuragiLivingDrops::paint(ui, area);
    } else {
        let message = texts.library_no_match(page.search.trim());
        YuragiText::body(&message).color(muted).show(ui);
    }
}
