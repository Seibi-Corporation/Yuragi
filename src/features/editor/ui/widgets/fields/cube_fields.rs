use egui::Ui;

use super::super::super::super::data::models::{Cube, CubeKind, Noise, Shape};
use super::super::super::state::EditorState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::YuragiSpacing;
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiNumberField,
};

/// What can be set in a block with energy.
pub struct CubeFields;

impl CubeFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let Some(was) = shape.cube else { return };
        let mut cube = was;
        ui.add_space(YuragiSpacing::GAP_8);
        if cube.kind.has_way() {
            let turn = YuragiButton::new(texts.cubes_turn, YuragiButtonVariant::Secondary);
            if turn.show(ui).clicked() {
                cube = cube.turned();
            }
            ui.add_space(YuragiSpacing::GAP_4);
        }
        match cube.kind {
            CubeKind::Repeater => {
                let mut delay = f32::from(cube.delay);
                let field = YuragiNumberField::new(texts.cubes_delay, ui.available_width());
                field.least(1.0).most(f32::from(Cube::SLOWEST)).show(ui, &mut delay);
                cube.delay = delay.round() as u8;
            }
            CubeKind::Note => {
                let mut note = f32::from(cube.note);
                let field = YuragiNumberField::new(texts.cubes_note, ui.available_width());
                field.least(0.0).most(f32::from(Cube::HIGHEST)).show(ui, &mut note);
                cube.note = note.round() as u8;
            }
            CubeKind::Comparator => {
                let ways = [
                    YuragiChoice { value: false, label: texts.cubes_compares },
                    YuragiChoice { value: true, label: texts.cubes_subtracts },
                ];
                let group = YuragiChoiceGroup::new(texts.cubes_does, &ways);
                if let Some(subtracts) = group.show(ui, cube.subtracts) {
                    cube.subtracts = subtracts;
                }
            }
            _ => {}
        }
        if cube != was {
            state.set_cube(shape.id, cube);
            if cube.kind == CubeKind::Note {
                state.room.play_note(cube.note, Noise::VOLUME);
            }
        }
    }
}
