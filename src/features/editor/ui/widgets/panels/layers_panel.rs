use egui::{Key, ScrollArea, Ui};

use super::super::super::super::data::models::Layer;
use super::super::super::state::{EditorState, LayerDraft};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiIconButton, YuragiText, YuragiTextField,
};
use crate::core::widgets::{YuragiScroll, YuragiScrollEdge};

/// The sheets of the page, the one on top first: which are seen, which are
/// locked, and the one that takes what is new.
pub struct LayersPanel;

/// The name of a layer, or its number while it has none.
fn layer_name(layer: &Layer, place: usize, texts: &YuragiTexts) -> String {
    if layer.name.is_empty() {
        texts.layers_number(&(place + 1).to_string())
    } else {
        layer.name.clone()
    }
}

impl LayersPanel {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let muted = YuragiColors::of(ui.ctx()).muted;
        let layers = state.diagram().layers();
        let used = state.layer();
        let scroll = ScrollArea::vertical().auto_shrink(false);
        YuragiScroll::show_to(YuragiScrollEdge::Bottom, scroll, ui.available_height(), ui, |ui| {
            // Room for the focus ring, which the edge would cut.
            ui.add_space(YuragiSpacing::GAP_4);
            YuragiText::new(texts.layers_title, YuragiTypography::TITLE_3).show(ui);
            let hint = YuragiText::new(texts.layers_hint, YuragiTypography::CAPTION);
            hint.color(muted).show(ui);
            ui.add_space(YuragiSpacing::GAP_8);
            for (place, layer) in layers.iter().enumerate().rev() {
                row(ui, texts, state, (place, layer), layer.id == used);
            }
            ui.add_space(YuragiSpacing::GAP_12);
            let place = layers.iter().position(|layer| layer.id == used).unwrap_or_default();
            if let Some(layer) = layers.get(place) {
                actions(ui, texts, state, (place, layer), layers.len());
            }
            ui.add_space(YuragiSpacing::GAP_8);
        });
    }
}

fn row(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    (place, layer): (usize, &Layer),
    is_used: bool,
) {
    let name = layer_name(layer, place, texts);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
        let (icon, label) = if layer.is_hidden {
            (YuragiIcons::EYE_CLOSED, texts.layers_show(&name))
        } else {
            (YuragiIcons::EYE, texts.layers_hide(&name))
        };
        if YuragiIconButton::new(icon, &label).small().show(ui).clicked() {
            state.change_layer(layer.id, |layer| layer.is_hidden = !layer.is_hidden);
        }
        let (icon, label) = if layer.is_locked {
            (YuragiIcons::LOCK, texts.layers_let_go(&name))
        } else {
            (YuragiIcons::LOCK_OPEN, texts.layers_lock(&name))
        };
        if YuragiIconButton::new(icon, &label).small().show(ui).clicked() {
            state.change_layer(layer.id, |layer| layer.is_locked = !layer.is_locked);
        }
        let variant =
            if is_used { YuragiButtonVariant::Primary } else { YuragiButtonVariant::Secondary };
        let count = state.diagram().count_in(layer.id).to_string();
        let label = texts.layers_count(&name, &count);
        let choose = YuragiButton::new(&label, variant).compact().selected(is_used);
        if choose.show(ui).clicked() {
            state.use_layer(layer.id);
            state.layer_draft = None;
        }
    });
    ui.add_space(YuragiSpacing::GAP_4);
}

/// What can be done with the one in use.
fn actions(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    (place, layer): (usize, &Layer),
    count: usize,
) {
    let name = layer_name(layer, place, texts);
    if let Some(draft) = state.layer_draft.as_mut().filter(|draft| draft.layer == layer.id) {
        let field = YuragiTextField::new(texts.layers_name).show(ui, &mut draft.name);
        if std::mem::take(&mut draft.is_new) {
            field.request_focus();
        }
        if field.lost_focus() {
            let new = draft.name.trim().to_owned();
            let is_kept = !ui.input(|input| input.key_pressed(Key::Escape));
            state.layer_draft = None;
            if is_kept {
                state.change_layer(layer.id, |layer| layer.name = new);
            }
        }
        return;
    }
    let button = |label| YuragiButton::new(label, YuragiButtonVariant::Secondary);
    if button(texts.layers_new).icon(YuragiIcons::PLUS).show(ui).clicked() {
        state.add_layer();
    }
    if state.selected_shapes().next().is_some() && count > 1 {
        ui.add_space(YuragiSpacing::GAP_4);
        if button(texts.layers_take).show(ui).clicked() {
            state.take_to_layer(layer.id);
        }
    }
    ui.add_space(YuragiSpacing::GAP_8);
    ui.horizontal(|ui| {
        let button = |icon, label| YuragiIconButton::new(icon, label).outlined();
        if button(YuragiIcons::PEN, texts.layers_rename).show(ui).clicked() {
            state.layer_draft = Some(LayerDraft { layer: layer.id, name, is_new: true });
        }
        let up = button(YuragiIcons::FRONT, texts.layers_up);
        if up.enabled(place + 1 < count).show(ui).clicked() {
            state.move_layer(place, place + 1);
        }
        let down = button(YuragiIcons::TO_BACK, texts.layers_down);
        if down.enabled(place > 0).show(ui).clicked() {
            state.move_layer(place, place - 1);
        }
        let remove = button(YuragiIcons::DELETE, texts.layers_remove);
        if remove.enabled(count > 1).show(ui).clicked() {
            state.remove_layer(layer.id);
        }
    });
}
