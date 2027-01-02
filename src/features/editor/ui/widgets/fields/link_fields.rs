use egui::Ui;

use super::super::super::super::data::models::{Diagram, PageWay, Shape};
use super::super::super::state::EditorState;
use super::super::panels::pages_menu::page_name;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiCheck, YuragiChoice, YuragiSelect, YuragiText, YuragiTextField};

/// Makes a link of a figure, without opening the blocks.
pub struct LinkFields;

/// The places where somebody can go, with their names. Nothing when there is
/// only one page.
pub fn page_ways(
    diagram: &Diagram,
    texts: &YuragiTexts,
    used: Option<PageWay>,
) -> Vec<(PageWay, String)> {
    let pages = diagram.pages();
    let is_lost = |way: &PageWay| match way {
        PageWay::To(id) => pages.iter().all(|page| page.id != *id),
        _ => pages.len() < 2,
    };
    let lost = used.filter(is_lost).map(|way| (way, texts.pages_lost.to_owned()));
    if pages.len() < 2 {
        return lost.into_iter().collect();
    }
    let near = [(PageWay::Next, texts.pages_next), (PageWay::Before, texts.pages_before)];
    let near = near.map(|(way, name)| (way, name.to_owned()));
    let each = pages.iter().enumerate();
    let each =
        each.map(|(index, page)| (PageWay::To(page.id), page_name(&page.name, index, texts)));
    near.into_iter().chain(each).chain(lost).collect()
}

impl LinkFields {
    /// The page of the internet that it opens.
    pub fn web(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let mut web = shape.web.clone();
        if YuragiTextField::new(texts.pages_web).show(ui, &mut web).changed()
            && web.len() <= Shape::LONGEST_WEB
        {
            state.set_web(shape.id, &web);
        }
        if !shape.web.trim().is_empty() && shape.address().is_none() {
            let color = YuragiColors::of(ui.ctx()).error.text;
            let wrong = YuragiText::new(texts.pages_web_wrong, YuragiTypography::CAPTION);
            wrong.color(color).show(ui);
        }
        ui.add_space(YuragiSpacing::GAP_8);
    }

    /// Only for who draws, or for everybody.
    pub fn private(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let is_on = state.selected_shapes().all(|shape| shape.is_private);
        if YuragiCheck::new(texts.pages_private, is_on).show(ui).clicked() {
            state.set_private(!is_on);
        }
        if is_on {
            let muted = YuragiColors::of(ui.ctx()).muted;
            let hint = YuragiText::new(texts.pages_private_hint, YuragiTypography::CAPTION);
            hint.color(muted).show(ui);
        }
    }

    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let used = state.link_of(shape.id);
        let ways = page_ways(state.diagram(), texts, used);
        if ways.is_empty() {
            return;
        }
        let none = YuragiChoice { value: None, label: texts.pages_no_link };
        let each = ways.iter().map(|(way, name)| YuragiChoice { value: Some(*way), label: name });
        let choices: Vec<_> = std::iter::once(none).chain(each).collect();
        if let Some(way) = YuragiSelect::new(texts.pages_link, &choices).show(ui, used) {
            state.set_link(shape.id, way);
        }
        ui.add_space(YuragiSpacing::GAP_8);
    }
}
