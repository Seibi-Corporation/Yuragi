use egui::Ui;

use super::super::super::super::data::models::PanelKind;
use super::super::super::state::{DeskState, EditorState};
use super::panel_grip::panel_name;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiCheck, YuragiIconButton, YuragiMenu, YuragiText,
};

/// The panels that are seen, and how to have them as they came.
pub struct DeskMenu;

impl DeskMenu {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, desk: &mut DeskState) {
        let button = YuragiIconButton::new(YuragiIcons::PANELS, texts.desk_title).show(ui);
        YuragiMenu::show_wide(&button, YuragiSizes::SELECT_MENU, |ui| {
            YuragiText::new(texts.desk_title, YuragiTypography::TITLE_3).show(ui);
            ui.add_space(YuragiSpacing::GAP_4);
            for kind in PanelKind::ALL {
                let is_on = Self::is_on(state, desk, kind);
                if YuragiCheck::new(panel_name(kind, texts), is_on).show(ui).clicked() {
                    Self::turn(state, desk, kind, !is_on);
                }
            }
            ui.add_space(YuragiSpacing::GAP_8);
            let reset = YuragiButton::new(texts.desk_reset, YuragiButtonVariant::Secondary);
            if reset.enabled(!desk.is_usual()).show(ui).clicked() {
                desk.reset();
            }
        });
    }

    fn is_on(state: &EditorState, desk: &DeskState, kind: PanelKind) -> bool {
        match kind {
            PanelKind::Shapes | PanelKind::Selection => !desk.spot(kind).is_hidden,
            PanelKind::Blocks => state.blocks().is_open,
            PanelKind::Film => state.reel.is_open,
            PanelKind::Layers => state.shows_layers,
        }
    }

    /// The blocks and the timeline have their own way to open.
    pub fn turn(state: &mut EditorState, desk: &mut DeskState, kind: PanelKind, is_on: bool) {
        match kind {
            PanelKind::Shapes | PanelKind::Selection => desk.hide(kind, !is_on),
            PanelKind::Blocks if state.blocks().is_open != is_on => state.toggle_blocks(),
            PanelKind::Film if state.reel.is_open != is_on => state.toggle_film(),
            PanelKind::Layers => state.shows_layers = is_on,
            _ => {}
        }
    }
}
