use egui::{PointerButton, Ui};

use super::super::super::super::data::models::{Cube, CubeKind};
use super::super::super::state::{CubeBrush, EditorState, LibraryState, NewObject};
use super::super::names::cube_names::cube_name;
use super::panel_tile::PanelTile;
use super::shapes_panel::answer;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSpacing, YuragiTypography};
use crate::core::widgets::YuragiText;

/// The blocks with energy. A click takes the brush, and the keyboard puts one
/// beside the others.
pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &mut LibraryState) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.cubes_brush, YuragiTypography::CAPTION).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_8);
    if PanelTile::icon(ui, YuragiIcons::ERASER, texts.cubes_erase).clicked() {
        state.take_brush(CubeBrush::Erase);
    }
    let groups: [(&str, &[CubeKind]); 4] = [
        (texts.cubes_sources, &CubeKind::SOURCES),
        (texts.cubes_lines, &CubeKind::LINES),
        (texts.cubes_machines, &CubeKind::MACHINES),
        (texts.cubes_plain, &CubeKind::PLAIN),
    ];
    for (title, kinds) in groups {
        YuragiText::new(title, YuragiTypography::LABEL).show(ui);
        PanelTile::grid(ui, |ui| {
            for kind in kinds {
                let taken = match state.cube_brush() {
                    Some(CubeBrush::Put(cube)) if cube.kind == *kind => Some(cube),
                    _ => None,
                };
                let cube = taken.unwrap_or_else(|| Cube::new(*kind));
                let response = PanelTile::cube(ui, cube, cube_name(*kind, texts), taken.is_some());
                if response.clicked_by(PointerButton::Primary) {
                    state.take_brush(CubeBrush::Put(cube));
                } else {
                    answer(ui, &response, state, || NewObject::Cube(cube));
                }
            }
        });
        ui.add_space(YuragiSpacing::GAP_12);
    }
    YuragiText::new(texts.cubes_textures, YuragiTypography::LABEL).show(ui);
    if PanelTile::icon(ui, YuragiIcons::PICTURE, texts.cubes_textures_choose).clicked() {
        library.textures.want();
    }
    if library.textures.pack().is_some()
        && PanelTile::icon(ui, YuragiIcons::UNDO, texts.cubes_textures_back).clicked()
    {
        library.textures.forget();
    }
    YuragiText::new(texts.cubes_textures_hint, YuragiTypography::CAPTION).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_4);
}
