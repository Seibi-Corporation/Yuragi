//! The names that the textures have in the packs that people make.

/// Each texture that is used, with the names it had in older packs.
const FACES: [&[&str]; 26] = [
    &["stone"],
    &["oak_planks", "planks_oak"],
    &["glass"],
    &["obsidian"],
    &["cobblestone"],
    &["lever"],
    &["redstone_block"],
    &["redstone_torch", "redstone_torch_on"],
    &["redstone_torch_off"],
    &["redstone_dust_dot"],
    &["redstone_dust_line0", "redstone_dust_line"],
    &["repeater", "repeater_off"],
    &["repeater_on"],
    &["comparator", "comparator_off"],
    &["comparator_on"],
    &["observer_top"],
    &["observer_front"],
    &["observer_back"],
    &["observer_back_on", "observer_back_lit"],
    &["redstone_lamp", "redstone_lamp_off"],
    &["redstone_lamp_on"],
    &["piston_side"],
    &["piston_top_sticky"],
    &["note_block", "noteblock"],
    &["oak_door_top", "door_wood_upper"],
    &["tnt_side"],
];

/// The name that the app uses for a file of a pack, or nothing when it does
/// not use it.
pub fn name_of(path: &str) -> Option<&'static str> {
    let path = path.strip_suffix(".png")?;
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    let is_block = folder.is_empty()
        || ["textures/block", "textures/blocks"].iter().any(|ending| folder.ends_with(ending));
    let face = FACES.iter().find(|names| names.contains(&name)).filter(|_| is_block)?;
    face.first().copied()
}
