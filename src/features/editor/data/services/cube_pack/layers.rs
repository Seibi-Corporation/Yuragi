//! How each block is put together with the textures of a pack. As in the ones of
//! the app, the front looks to the right. A block has 16 parts in each side.

use super::super::super::models::{Cube, CubeKind};
use super::super::CubeLook;
use super::super::cube_skins::{OFF, ON, Rgb, between};

const ALL: [f32; 4] = [0.0, 0.0, 16.0, 16.0];
const SAME: Rgb = [255; 3];
const PRESSED: Rgb = [176; 3];

/// A part of a texture over the ones before.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    pub face: &'static str,
    /// From where in the texture, and to where in the block.
    pub from: [f32; 4],
    pub to: [f32; 4],
    /// How many quarters of a turn, before it is put.
    pub turns: usize,
    /// How much it leans, from its lowest point.
    pub lean: f32,
    pub tint: Rgb,
}

const fn whole(face: &'static str) -> Layer {
    cut(face, ALL, ALL)
}

const fn cut(face: &'static str, from: [f32; 4], to: [f32; 4]) -> Layer {
    Layer { face, from, to, turns: 0, lean: 0.0, tint: SAME }
}

/// The same place in the texture and in the block.
const fn part(face: &'static str, area: [f32; 4]) -> Layer {
    cut(face, area, area)
}

/// One that was drawn with its front up.
const fn ahead(face: &'static str, from: [f32; 4], to: [f32; 4]) -> Layer {
    Layer { turns: 1, ..cut(face, from, to) }
}

pub fn of(look: CubeLook) -> Vec<Layer> {
    let is_on = look.level > 0;
    let pressed = if is_on { PRESSED } else { SAME };
    match look.kind {
        CubeKind::Stone => vec![whole("stone")],
        CubeKind::Planks => vec![whole("oak_planks")],
        CubeKind::Glass => vec![whole("glass")],
        CubeKind::Obsidian => vec![whole("obsidian")],
        CubeKind::Core => vec![whole("redstone_block")],
        CubeKind::Note => vec![whole("note_block")],
        CubeKind::Lamp => vec![whole(if is_on { "redstone_lamp_on" } else { "redstone_lamp" })],
        CubeKind::Lever => {
            let lean = if is_on { 0.6 } else { -0.6 };
            vec![
                Layer { lean, ..whole("lever") },
                cut("cobblestone", [3.0, 0.0, 10.0, 4.0], [3.0, 12.0, 10.0, 4.0]),
            ]
        }
        CubeKind::StoneButton | CubeKind::WoodButton => {
            let is_wood = look.kind == CubeKind::WoodButton;
            let face = if is_wood { "oak_planks" } else { "stone" };
            vec![Layer { tint: pressed, ..part(face, [3.0, 4.0, 10.0, 8.0]) }]
        }
        CubeKind::Plate => {
            vec![Layer { tint: pressed, ..part("stone", [1.0, 1.0, 14.0, 14.0]) }]
        }
        CubeKind::Torch => vec![ahead(torch(is_on), ALL, ALL)],
        CubeKind::Dust => dust(look),
        CubeKind::Repeater => {
            let behind = 10.0 - f32::from(look.delay) * 2.0;
            let face = if is_on { "repeater_on" } else { "repeater" };
            vec![ahead(face, ALL, ALL), light(is_on, [12.0, 7.0]), light(is_on, [behind, 7.0])]
        }
        CubeKind::Comparator => {
            let face = if is_on { "comparator_on" } else { "comparator" };
            vec![
                ahead(face, ALL, ALL),
                light(is_on, [3.0, 4.0]),
                light(is_on, [3.0, 10.0]),
                light(look.subtracts, [12.0, 7.0]),
            ]
        }
        CubeKind::Observer => {
            let back = if is_on { "observer_back_on" } else { "observer_back" };
            vec![
                ahead("observer_top", ALL, ALL),
                part("observer_front", [13.0, 0.0, 3.0, 16.0]),
                cut(back, [6.0, 0.0, 3.0, 16.0], [0.0, 0.0, 3.0, 16.0]),
            ]
        }
        CubeKind::Piston | CubeKind::StickyPiston => {
            let body = [0.0, 4.0, 16.0, 12.0];
            let mut layers = vec![ahead("piston_side", body, [0.0, 0.0, 12.0, 16.0])];
            if !is_on {
                layers.extend(head(look));
            }
            layers
        }
        CubeKind::Door if is_on => vec![part("oak_door_top", [0.0, 0.0, 3.0, 16.0])],
        CubeKind::Door => vec![whole("oak_door_top")],
        CubeKind::Bomb => vec![whole("tnt_side")],
    }
}

/// What a piston puts in the next cell.
pub fn arm(look: CubeLook) -> Vec<Layer> {
    let rod = ahead("piston_side", [6.0, 0.0, 4.0, 4.0], [0.0, 6.0, 12.0, 4.0]);
    std::iter::once(rod).chain(head(look)).collect()
}

fn head(look: CubeLook) -> Vec<Layer> {
    let top = ahead("piston_side", [0.0, 0.0, 16.0, 4.0], [12.0, 0.0, 4.0, 16.0]);
    let glue = cut("piston_top_sticky", [7.0, 0.0, 2.0, 16.0], [14.0, 0.0, 2.0, 16.0]);
    let is_sticky = look.kind == CubeKind::StickyPiston;
    std::iter::once(top).chain(is_sticky.then_some(glue)).collect()
}

const fn torch(is_on: bool) -> &'static str {
    if is_on { "redstone_torch" } else { "redstone_torch_off" }
}

/// A small torch, seen from above.
const fn light(is_on: bool, [x, y]: [f32; 2]) -> Layer {
    cut(torch(is_on), [7.0, 6.0, 2.0, 2.0], [x, y, 2.0, 2.0])
}

/// The textures of the dust are gray, and here they get the color of the
/// energy.
fn dust(look: CubeLook) -> Vec<Layer> {
    let tint = between(OFF, ON, f32::from(look.level) / f32::from(Cube::FULL));
    let line = "redstone_dust_line0";
    let (top, bottom) = ([0.0, 0.0, 16.0, 8.0], [0.0, 8.0, 16.0, 8.0]);
    let sides = [
        part(line, top),
        ahead(line, top, [8.0, 0.0, 8.0, 16.0]),
        part(line, bottom),
        ahead(line, bottom, [0.0, 0.0, 8.0, 16.0]),
    ];
    let links = look.sides();
    let sides = sides.into_iter().enumerate();
    let sides = sides.filter(|(index, _)| links & (1 << index) != 0).map(|(_, layer)| layer);
    let dot = (!look.is_straight()).then_some(whole("redstone_dust_dot"));
    sides.chain(dot).map(|layer| Layer { tint, ..layer }).collect()
}
