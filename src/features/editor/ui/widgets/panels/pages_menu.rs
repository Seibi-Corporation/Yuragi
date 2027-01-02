use egui::{Frame, Key, ScrollArea, Ui};

use super::super::super::state::{EditorState, PageDraft};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::YuragiScroll;
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiIconButton,
    YuragiMenu, YuragiText, YuragiTextField,
};

/// The pages of the document, and what can be done with the one that is seen.
pub struct PagesMenu;

/// The name of a page, or its number while it has none.
pub fn page_name(name: &str, index: usize, texts: &YuragiTexts) -> String {
    if name.is_empty() { texts.pages_number(&(index + 1).to_string()) } else { name.to_owned() }
}

impl PagesMenu {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let (pages, current) = (state.diagram().pages(), state.diagram().page());
        let name = pages.get(current).map_or("", |page| page.name.as_str());
        let name = page_name(name, current, texts);
        let count = pages.len().to_string();
        let label = texts.pages_title_now(&name, &count);
        let button = YuragiIconButton::new(YuragiIcons::PAGES, &label).show(ui);
        if button.clicked() {
            state.page_draft = None;
        }
        YuragiMenu::show(&button, |ui| {
            YuragiText::new(texts.pages_title, YuragiTypography::TITLE_3).show(ui);
            ui.add_space(YuragiSpacing::GAP_4);
            list(ui, texts, state);
            ui.add_space(YuragiSpacing::GAP_8);
            actions(ui, texts, state, &name);
        });
    }
}

fn list(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let (pages, current) = (state.diagram().pages(), state.diagram().page());
    let names: Vec<_> =
        pages.iter().enumerate().map(|(index, page)| page_name(&page.name, index, texts)).collect();
    let choices: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(value, label)| YuragiChoice { value, label: label.as_str() })
        .collect();
    let scroll = ScrollArea::vertical().max_height(YuragiSizes::PAGES_TALL);
    YuragiScroll::show(scroll, ui, |ui| {
        // Room for the focus ring, which the edge would cut.
        ui.add_space(YuragiSpacing::GAP_4);
        let group = YuragiChoiceGroup::new(texts.pages_title, &choices).without_title();
        if let Some(page) = group.show(ui, current) {
            state.turn_to(page);
            state.page_draft = None;
        }
        ui.add_space(YuragiSpacing::GAP_4);
    });
}

fn actions(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, name: &str) {
    let (count, page) = (state.diagram().pages().len(), state.diagram().page());
    if let Some(draft) = state.page_draft.as_mut().filter(|draft| draft.page == page) {
        let field = YuragiTextField::new(texts.pages_name).show(ui, &mut draft.name);
        if std::mem::take(&mut draft.is_new) {
            field.request_focus();
        }
        if field.lost_focus() {
            let (name, is_kept) =
                (draft.name.clone(), !ui.input(|input| input.key_pressed(Key::Escape)));
            state.page_draft = None;
            if is_kept {
                state.name_page(page, &name);
            }
        }
        return;
    }
    let new = YuragiButton::new(texts.pages_new, YuragiButtonVariant::Secondary);
    if new.icon(YuragiIcons::PLUS).show(ui).clicked() {
        state.add_page();
    }
    ui.add_space(YuragiSpacing::GAP_8);
    ui.horizontal(|ui| {
        let button = |icon, label| YuragiIconButton::new(icon, label).outlined();
        if button(YuragiIcons::PEN, texts.pages_rename).show(ui).clicked() {
            state.page_draft = Some(PageDraft { page, name: name.to_owned(), is_new: true });
        }
        if button(YuragiIcons::DUPLICATE, texts.pages_copy).show(ui).clicked() {
            state.copy_page(page, texts.pages_copy_of(name));
        }
        let is_first = page == 0;
        let earlier = button(YuragiIcons::BACK, texts.pages_earlier);
        if earlier.enabled(!is_first).show(ui).clicked() {
            state.move_page(page, page - 1);
        }
        let later = button(YuragiIcons::ARROW, texts.pages_later);
        if later.enabled(page + 1 < count).show(ui).clicked() {
            state.move_page(page, page + 1);
        }
        let remove = button(YuragiIcons::DELETE, texts.pages_remove);
        if remove.enabled(count > 1).show(ui).clicked() {
            state.remove_page(page);
        }
    });
}

/// The pages as tabs, when there are several.
pub fn page_tabs(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let (pages, current) = (state.diagram().pages(), state.diagram().page());
    // Room for the focus ring, which the edge of the scroll would cut.
    let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
    YuragiScroll::show(ScrollArea::horizontal().id_salt("yuragi_pages"), ui, |ui| {
        let row = inset.show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
                for (index, page) in pages.iter().enumerate() {
                    let name = page_name(&page.name, index, texts);
                    let is_on = index == current;
                    let variant = if is_on {
                        YuragiButtonVariant::Secondary
                    } else {
                        YuragiButtonVariant::Text
                    };
                    let tab = YuragiButton::new(&name, variant).compact().selected(is_on).show(ui);
                    if is_on && state.sees_page {
                        tab.scroll_to_me(None);
                    }
                    if tab.clicked() {
                        state.turn_to(index);
                    }
                }
            })
        });
        row.response
    });
    state.sees_page = false;
}
