use std::sync::Arc;

use egui::{Context, Id, Ui};

use super::super::super::super::data::models::{CircuitGroup, CircuitKind, Diagram};
use super::super::super::super::data::services::circuit;
use super::super::super::state::{EditorState, NewObject};
use super::super::names::circuit_names::{circuit_group_name, circuit_name};
use super::panel_tile::PanelTile;
use super::shapes_panel::answer;
use crate::core::l10n::{YuragiSearch, YuragiTexts};
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiFold, YuragiText, YuragiTextField};

/// The circuits that are ready, as a tree: from a gate to a computer.
pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    YuragiTextField::new(texts.circuits_search).show(ui, &mut state.circuit_tree.search);
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.circuits_hint, YuragiTypography::CAPTION).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_12);
    let search = state.circuit_tree.search.trim().to_owned();
    let is_found = |kind: &&CircuitKind| YuragiSearch::finds(circuit_name(**kind, texts), &search);
    // It gives the program of the processor of all these circuits.
    let mut has_some = YuragiSearch::finds(texts.compiler_title, &search);
    if has_some {
        if PanelTile::icon(ui, YuragiIcons::FROM_TEXT, texts.compiler_title).clicked() {
            state.open_compiler(None, texts.compiler_example);
        }
        ui.add_space(YuragiSpacing::GAP_8);
    }
    for group in CircuitGroup::ALL {
        let found: Vec<_> = group.kinds().iter().filter(is_found).collect();
        if found.is_empty() {
            continue;
        }
        has_some = true;
        let is_open = state.circuit_tree.is_open(group);
        let fold = YuragiFold::new(circuit_group_name(group, texts), is_open);
        if fold.show(ui).clicked() && search.is_empty() {
            state.circuit_tree.turn(group);
        }
        if !is_open {
            continue;
        }
        PanelTile::grid(ui, |ui| {
            for kind in found {
                let Some(pieces) = drawn(ui.ctx(), *kind) else { continue };
                let response = PanelTile::circuit(ui, &pieces, circuit_name(*kind, texts));
                answer(ui, &response, state, || NewObject::Pieces(Diagram::clone(&pieces)));
            }
        });
        ui.add_space(YuragiSpacing::GAP_12);
    }
    if !has_some {
        YuragiText::new(texts.circuits_none, YuragiTypography::BODY).show(ui);
    }
    ui.add_space(YuragiSpacing::GAP_4);
}

/// Its sheet is read once.
pub fn drawn(ctx: &Context, kind: CircuitKind) -> Option<Arc<Diagram>> {
    let id = Id::unique(("yuragi_circuit", kind));
    if let Some(kept) = ctx.data(|data| data.get_temp::<Arc<Diagram>>(id)) {
        return Some(kept);
    }
    let new = Arc::new(circuit(kind)?);
    ctx.data_mut(|data| data.insert_temp(id, Arc::clone(&new)));
    Some(new)
}
