use egui::Ui;

use super::super::super::super::data::services::{Arrange, Toward};
use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiSelect, YuragiText,
};

/// The shapes put in order by themselves.
pub struct ArrangeFields;

impl ArrangeFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        YuragiText::new(texts.reading_arrange, YuragiTypography::LABEL).show(ui);
        let ways = Arrange::ALL.map(|value| YuragiChoice { value, label: name(value, texts) });
        let select = YuragiSelect::new(texts.reading_arrange_way, &ways);
        // It is seen as soon as it is chosen.
        let chosen = select.show(ui, state.arrange_way);
        if let Some(way) = chosen {
            state.arrange_way = way;
        }
        ui.add_space(YuragiSpacing::GAP_4);
        let button = YuragiButton::new(texts.reading_arrange, YuragiButtonVariant::Secondary);
        if button.show(ui).clicked() || chosen.is_some() {
            state.arrange();
        }
        let muted = YuragiColors::of(ui.ctx()).muted;
        let hint = YuragiText::new(texts.reading_arrange_hint, YuragiTypography::CAPTION);
        hint.color(muted).show(ui);
    }
}

const fn name(way: Arrange, texts: &YuragiTexts) -> &'static str {
    match way {
        Arrange::Flow(Toward::Down) => texts.reading_flow_down,
        Arrange::Flow(Toward::Right) => texts.reading_flow_right,
        Arrange::Flow(Toward::Up) => texts.reading_flow_up,
        Arrange::Flow(Toward::Left) => texts.reading_flow_left,
        Arrange::Tree(Toward::Right | Toward::Left) => texts.reading_tree_right,
        Arrange::Tree(_) => texts.reading_tree_down,
        Arrange::Radial => texts.reading_radial,
        Arrange::Organic => texts.reading_organic,
        Arrange::Circle => texts.reading_circle,
        Arrange::Grid => texts.reading_grid,
    }
}
