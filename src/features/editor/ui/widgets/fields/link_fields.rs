use egui::Ui;

use super::super::super::super::data::models::{Diagram, PageWay, Shape};
use super::super::super::state::EditorState;
use super::super::panels::pages_menu::page_name;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::YuragiSpacing;
use crate::core::widgets::{YuragiChoice, YuragiSelect};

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
