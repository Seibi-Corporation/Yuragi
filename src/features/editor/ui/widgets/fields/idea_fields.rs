use egui::Ui;

use super::super::super::super::data::models::{ObjectId, Side};
use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcon, YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiText};

/// What the keys of a mind map do, for who uses the pointer. And the same for
/// the lanes.
pub struct IdeaFields;

impl IdeaFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, id: ObjectId) {
        ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
        if press(ui, texts.ideas_branch, YuragiIcons::MAP) {
            state.add_branch(id, None);
        }
        // The first idea has none beside it.
        if state.ideas().parent(id).is_some() {
            if press(ui, texts.ideas_beside, YuragiIcons::PLUS) {
                state.add_neighbor(id, Side::Bottom);
            }
            if press(ui, texts.ideas_up, YuragiIcons::RISE) {
                state.reorder_idea(id, true);
            }
            if press(ui, texts.ideas_down, YuragiIcons::SINK) {
                state.reorder_idea(id, false);
            }
        }
        let muted = YuragiColors::of(ui.ctx()).muted;
        YuragiText::new(texts.ideas_hint, YuragiTypography::CAPTION).color(muted).show(ui);
        ui.add_space(YuragiSpacing::GAP_8);
    }

    pub fn lane(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, id: ObjectId) {
        ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
        if press(ui, texts.lanes_add, YuragiIcons::PLUS) {
            state.add_lane(id, false);
        }
        if press(ui, texts.lanes_before, YuragiIcons::RISE) {
            state.reorder_lane(id, true);
        }
        if press(ui, texts.lanes_after, YuragiIcons::SINK) {
            state.reorder_lane(id, false);
        }
        let muted = YuragiColors::of(ui.ctx()).muted;
        YuragiText::new(texts.lanes_hint, YuragiTypography::CAPTION).color(muted).show(ui);
        ui.add_space(YuragiSpacing::GAP_8);
    }
}

fn press(ui: &mut Ui, words: &str, icon: YuragiIcon) -> bool {
    YuragiButton::new(words, YuragiButtonVariant::Secondary).icon(icon).show(ui).clicked()
}
