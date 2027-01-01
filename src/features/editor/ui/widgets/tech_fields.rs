use egui::Ui;

use super::super::super::data::models::{Shape, Tech, TechKind, TechMove};
use super::super::state::{EditorState, LibraryState};
use super::tech_names::{tech_kind_name, tech_move_name};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiSelect, YuragiText, YuragiTextField,
};

/// What can be set in the card of a technology.
pub struct TechFields;

impl TechFields {
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
        shape: &Shape,
    ) {
        let Some(was) = &shape.tech else { return };
        let mut tech = was.clone();
        ui.add_space(YuragiSpacing::GAP_8);
        let field = YuragiTextField::new(texts.techs_name).show(ui, &mut tech.name);
        tech.name = tech.name.chars().take(Tech::LONGEST).collect();
        let kinds = TechKind::ALL
            .map(|kind| YuragiChoice { value: kind, label: tech_kind_name(kind, texts) });
        if let Some(kind) = YuragiSelect::new(texts.techs_kind, &kinds).show(ui, tech.kind) {
            tech.kind = kind;
        }
        let moves =
            TechMove::ALL.map(|one| YuragiChoice { value: one, label: tech_move_name(one, texts) });
        if let Some(one) = YuragiSelect::new(texts.techs_move, &moves).show(ui, tech.movement) {
            tech.movement = one;
        }
        ui.add_space(YuragiSpacing::GAP_8);
        let logo = YuragiButton::new(texts.techs_logo, YuragiButtonVariant::Secondary);
        if logo.show(ui).clicked() {
            library.logo_desk.want(&tech.name);
        }
        let muted = YuragiColors::of(ui.ctx()).muted;
        YuragiText::new(texts.techs_logo_hint, YuragiTypography::CAPTION).color(muted).show(ui);
        if tech != *was {
            state.set_tech(shape.id, tech);
        }
        if field.lost_focus() {
            state.close_step();
        }
    }
}
