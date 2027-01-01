use egui::Ui;

use super::super::super::super::data::models::{Connector, LineStyle, LineWay, Tip};
use super::super::super::state::EditorState;
use super::super::names::editor_names::tip_name;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::YuragiSpacing;
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiSelect, YuragiTextField,
};

/// What can be set in a connector: its line, its ends and its words.
pub struct ConnectorFields;

impl ConnectorFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, one: &Connector) {
        ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
        let mut look = one.look.clone();
        let tips = Tip::ALL.map(|value| YuragiChoice { value, label: tip_name(value, texts) });
        let [start, end] = one.tips();
        if let Some(tip) = YuragiSelect::new(texts.uml_start_tip, &tips).show(ui, start) {
            look.start = tip;
        }
        if let Some(tip) = YuragiSelect::new(texts.uml_end_tip, &tips).show(ui, end) {
            look.end = Some(tip);
        }
        let lines = LineStyle::ALL.map(|value| YuragiChoice {
            value,
            label: match value {
                LineStyle::Solid => texts.uml_solid,
                LineStyle::Dashed => texts.uml_dashed,
                LineStyle::Dotted => texts.uml_dotted,
                LineStyle::Thick => texts.uml_thick,
            },
        });
        if let Some(line) = YuragiSelect::new(texts.uml_line, &lines).show(ui, look.line) {
            look.line = line;
        }
        let ways = LineWay::ALL.map(|value| YuragiChoice {
            value,
            label: match value {
                LineWay::Square => texts.uml_square,
                LineWay::Straight => texts.uml_straight,
                LineWay::Curved => texts.uml_curved,
            },
        });
        if let Some(way) = YuragiSelect::new(texts.uml_way, &ways).show(ui, look.way) {
            look.way = way;
        }
        for (label, words) in [
            (texts.uml_words, &mut look.words),
            (texts.uml_start_words, &mut look.start_words),
            (texts.uml_end_words, &mut look.end_words),
        ] {
            YuragiTextField::new(label).show(ui, words);
        }
        if look != one.look {
            state.set_look(one.id, look);
        }
        let turn = YuragiButton::new(texts.uml_turn, YuragiButtonVariant::Secondary);
        if turn.show(ui).clicked() {
            state.turn_connector(one.id);
        }
        ui.add_space(YuragiSpacing::GAP_16);
    }
}
