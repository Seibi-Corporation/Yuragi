use egui::{Align, Layout, Ui};

use super::super::state::EditorState;
use super::document_keys::present;
use super::editor_toolbar::tip;
use super::film_panel::{times, transport, video_button};
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::YuragiAction;
use crate::core::theme::{YuragiIcons, YuragiSpacing};
use crate::core::widgets::{YuragiChoice, YuragiChoiceGroup, YuragiIconButton};

/// What goes under the canvas of the studio: its time, and how it is presented.
pub struct StageControls;

impl StageControls {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
            transport(ui, texts, state);
            let has_stop = state.diagram().film().stops_at(state.reel.time);
            let words = if has_stop { texts.studio_stop_remove } else { texts.studio_stop };
            let stop = YuragiIconButton::new(YuragiIcons::WAIT, words).selected(has_stop);
            if stop.show(ui).clicked() {
                state.toggle_stop();
            }
            times(ui, texts, state);
        });
        ui.add_space(YuragiSpacing::GAP_4);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
            let ways = [
                YuragiChoice { value: true, label: texts.studio_live },
                YuragiChoice { value: false, label: texts.studio_video },
            ];
            let group = YuragiChoiceGroup::new(texts.studio_way, &ways).without_title();
            if let Some(is_live) = group.show(ui, state.reel.is_live) {
                state.reel.is_live = is_live;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = texts.studio_present;
                let keys = tip(ui, texts, label, YuragiAction::Present);
                let show = YuragiIconButton::new(YuragiIcons::PRESENT, label).tip(&keys);
                if show.show(ui).clicked() {
                    present(ui, state);
                }
                video_button(ui, texts, state);
            });
        });
    }
}
