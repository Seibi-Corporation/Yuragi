use egui::{Frame, ScrollArea, Ui};

use super::super::super::super::data::models::{Background, Pattern};
use super::super::super::state::EditorState;
use super::super::fields::arrange_fields::ArrangeFields;
use super::super::names::editor_names::{backdrop_name, dress_name};
use super::panel_tile::PanelTile;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBackdrop, YuragiColors, YuragiDress, YuragiSpacing, YuragiSwatchColors, YuragiTheme,
    YuragiTypography,
};
use crate::core::widgets::{
    YuragiCheck, YuragiChoice, YuragiChoiceGroup, YuragiSwatchChoice, YuragiSwatchPicker,
    YuragiText,
};
use crate::core::widgets::{YuragiScroll, YuragiScrollEdge};

/// The color and the pattern behind the diagram.
pub struct BackgroundPanel;

impl BackgroundPanel {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
        let scroll = ScrollArea::vertical().id_salt("background").auto_shrink(false);
        YuragiScroll::show_to(YuragiScrollEdge::Bottom, scroll, ui.available_height(), ui, |ui| {
            inset.show(ui, |ui| content(ui, texts, state))
        });
    }
}

fn content(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let background = state.diagram().background;
    let Background { color, pattern, dress, is_hand } = background;
    YuragiText::new(texts.editor_background, YuragiTypography::TITLE_3).show(ui);
    ui.add_space(YuragiSpacing::GAP_8);
    let app = YuragiTheme::current(ui.ctx());
    let colors = YuragiBackdrop::ALL.map(|value| {
        let on_it = YuragiColors::for_theme(value.theme(app));
        let outline = YuragiColors::for_theme(app).border;
        let fill = value.color(app);
        let colors = YuragiSwatchColors { fill, outline, text: on_it.text, glow: fill };
        YuragiSwatchChoice { value, label: backdrop_name(value, texts), colors }
    });
    // The other themes bring their own background.
    if dress.is_usual() {
        let picker = YuragiSwatchPicker::new(texts.editor_color, &colors);
        if let Some(color) = picker.show(ui, Some(color)) {
            state.set_background(Background { color, ..background });
        }
        ui.add_space(YuragiSpacing::GAP_12);
    }
    let patterns = [
        YuragiChoice { value: Pattern::Dots, label: texts.editor_dots },
        YuragiChoice { value: Pattern::Lines, label: texts.editor_lines },
        YuragiChoice { value: Pattern::Plain, label: texts.editor_plain },
    ];
    let group = YuragiChoiceGroup::new(texts.editor_pattern, &patterns);
    if let Some(pattern) = group.show(ui, pattern) {
        state.set_background(Background { pattern, ..background });
    }
    ui.add_space(YuragiSpacing::GAP_8);
    if YuragiCheck::new(texts.editor_hand, is_hand).show(ui).clicked() {
        state.set_background(Background { is_hand: !is_hand, ..background });
    }
    ui.add_space(YuragiSpacing::GAP_8);
    YuragiText::new(texts.editor_dress, YuragiTypography::LABEL).show(ui);
    PanelTile::grid(ui, |ui| {
        for value in YuragiDress::ALL {
            let name = dress_name(value, texts);
            if PanelTile::dress(ui, value, color, name, value == dress).clicked() {
                state.set_background(Background { dress: value, ..background });
            }
        }
    });
    if state.can_arrange() {
        ui.add_space(YuragiSpacing::GAP_16);
        ArrangeFields::show(ui, texts, state);
    }
}
