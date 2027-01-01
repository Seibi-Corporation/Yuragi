use super::super::super::super::data::models::CubeKind;
use crate::core::l10n::YuragiTexts;

#[must_use]
pub const fn cube_name(kind: CubeKind, texts: &YuragiTexts) -> &'static str {
    match kind {
        CubeKind::Stone => texts.cubes_stone,
        CubeKind::Planks => texts.cubes_planks,
        CubeKind::Glass => texts.cubes_glass,
        CubeKind::Obsidian => texts.cubes_obsidian,
        CubeKind::Lever => texts.cubes_lever,
        CubeKind::StoneButton => texts.cubes_stone_button,
        CubeKind::WoodButton => texts.cubes_wood_button,
        CubeKind::Plate => texts.cubes_plate,
        CubeKind::Core => texts.cubes_core,
        CubeKind::Torch => texts.cubes_torch,
        CubeKind::Dust => texts.cubes_dust,
        CubeKind::Repeater => texts.cubes_repeater,
        CubeKind::Comparator => texts.cubes_comparator,
        CubeKind::Observer => texts.cubes_observer,
        CubeKind::Lamp => texts.cubes_lamp,
        CubeKind::Piston => texts.cubes_piston,
        CubeKind::StickyPiston => texts.cubes_sticky_piston,
        CubeKind::Note => texts.cubes_note_block,
        CubeKind::Door => texts.cubes_door,
        CubeKind::Bomb => texts.cubes_bomb,
    }
}
