use egui::Ui;

use super::super::super::super::data::models::Shape;
use super::super::super::super::data::services::Combining;
use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiIconButton, YuragiText};

/// What changes the figure itself: its points, and putting several together.
pub struct FigureFields;

impl FigureFields {
    /// The button that shows the points, and how they are used.
    pub fn points(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        if shape.is_math() {
            ui.add_space(YuragiSpacing::GAP_4);
            let button = YuragiButton::new(texts.math_edit, YuragiButtonVariant::Secondary);
            if button.icon(YuragiIcons::FORMULA).show(ui).clicked() {
                state.open_math();
            }
            return;
        }
        if !shape.kind.has_points() || shape.picture.is_some() {
            return;
        }
        ui.add_space(YuragiSpacing::GAP_4);
        let is_open = state.points().is_some();
        let label = if is_open { texts.editor_points_done } else { texts.editor_points };
        let button = YuragiButton::new(label, YuragiButtonVariant::Secondary);
        if button.icon(YuragiIcons::PEN).show(ui).clicked() {
            if is_open {
                state.stop_points();
            } else {
                state.edit_points(shape.id);
            }
        }
        if is_open {
            let muted = YuragiColors::of(ui.ctx()).muted;
            let hint = YuragiText::new(texts.editor_points_hint, YuragiTypography::CAPTION);
            hint.color(muted).show(ui);
        }
    }

    /// The four ways to make one figure of several.
    pub fn combine(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        if !state.can_combine() {
            return;
        }
        ui.add_space(YuragiSpacing::GAP_4);
        YuragiText::new(texts.editor_combine, YuragiTypography::LABEL).show(ui);
        ui.horizontal(|ui| {
            for combining in Combining::ALL {
                let (icon, label) = match combining {
                    Combining::Join => (YuragiIcons::JOIN, texts.editor_combine_join),
                    Combining::Cut => (YuragiIcons::CUT, texts.editor_combine_cut),
                    Combining::Share => (YuragiIcons::SHARE, texts.editor_combine_share),
                    Combining::Except => (YuragiIcons::EXCEPT, texts.editor_combine_except),
                };
                let button = YuragiIconButton::new(icon, label).outlined();
                if button.show(ui).clicked() {
                    state.combine(combining);
                }
            }
        });
    }
}
