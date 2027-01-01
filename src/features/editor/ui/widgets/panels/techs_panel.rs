use egui::Ui;

use super::super::super::super::data::models::{Label, Tech, TechKind};
use super::super::super::super::data::services::techs;
use super::super::super::state::{EditorState, LibraryState, NewObject};
use super::super::names::tale_names::label_words;
use super::super::names::tech_names::tech_kind_name;
use super::panel_tile::PanelTile;
use super::shapes_panel::answer;
use crate::core::l10n::{YuragiSearch, YuragiTexts};
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiText, YuragiTextField};

/// The cards of technologies, that are found by their name.
pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &mut LibraryState) {
    YuragiTextField::new(texts.techs_search).show(ui, &mut state.tech_search);
    ui.add_space(YuragiSpacing::GAP_8);
    let is_busy = library.logo_desk.is_busy();
    let bring = if is_busy { texts.techs_bringing } else { texts.techs_bring };
    if PanelTile::icon(ui, YuragiIcons::SAVE, bring).clicked() && !is_busy {
        library.download_logos(ui.ctx());
    }
    if PanelTile::icon(ui, YuragiIcons::PICTURE, texts.techs_logos).clicked() {
        library.logos.want();
    }
    if library.logos.pack().is_some()
        && PanelTile::icon(ui, YuragiIcons::UNDO, texts.cubes_textures_back).clicked()
    {
        library.logos.forget();
    }
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.techs_logos_hint, YuragiTypography::CAPTION).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_12);
    let search = state.tech_search.trim().to_owned();
    let found: Vec<_> = techs(&search).collect();
    let things = Label::THINGS.map(|one| Tech::thing(label_words(one, texts), one));
    let things: Vec<_> =
        things.into_iter().filter(|one| YuragiSearch::finds(&one.name, &search)).collect();
    if !things.is_empty() {
        YuragiText::new(texts.techs_things, YuragiTypography::LABEL).show(ui);
        PanelTile::grid(ui, |ui| {
            for tech in &things {
                let response = PanelTile::tech(ui, tech);
                answer(ui, &response, state, || NewObject::Tech(tech.clone()));
            }
        });
        ui.add_space(YuragiSpacing::GAP_12);
    }
    for kind in TechKind::ALL {
        let mut cards = found.iter().filter(|(_, one, _)| *one == kind).peekable();
        if cards.peek().is_none() {
            continue;
        }
        YuragiText::new(tech_kind_name(kind, texts), YuragiTypography::LABEL).show(ui);
        PanelTile::grid(ui, |ui| {
            for (name, ..) in cards {
                let tech = Tech::new(name, kind);
                let response = PanelTile::tech(ui, &tech);
                answer(ui, &response, state, || NewObject::Tech(tech.clone()));
            }
        });
        ui.add_space(YuragiSpacing::GAP_12);
    }
    // One that is not in the list can be added too, with its name.
    if found.is_empty() && things.is_empty() {
        let tech = Tech::new(&search, TechKind::Tool);
        let response = PanelTile::tech(ui, &tech);
        answer(ui, &response, state, || NewObject::Tech(tech.clone()));
    }
    ui.add_space(YuragiSpacing::GAP_4);
}
