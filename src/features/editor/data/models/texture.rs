use serde::{Deserialize, Serialize};

use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiCanvas, YuragiMotion};

/// What covers a figure besides its color, repeated as many times as it fits.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Texture {
    pub skin: Skin,
    /// In parts of a hundred of its usual size.
    pub size: f32,
}

/// How each one looks is in `services/skin_maker.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Skin {
    Wood,
    Planks,
    Stone,
    Cobble,
    Brick,
    Metal,
    Gold,
    Grass,
    Dirt,
    Sand,
    Leaves,
    Water,
    Lava,
    Ice,
    Fabric,
    Paper,
    Carbon,
    Circuit,
    Checker,
    Stripes,
    Dots,
    Hatch,
    Bricks,
    /// The photo of the figure, one beside another.
    Photo,
}

impl Skin {
    /// The ones that need nothing else.
    pub const ALL: [Self; 23] = [
        Self::Wood,
        Self::Planks,
        Self::Stone,
        Self::Cobble,
        Self::Brick,
        Self::Metal,
        Self::Gold,
        Self::Grass,
        Self::Dirt,
        Self::Sand,
        Self::Leaves,
        Self::Water,
        Self::Lava,
        Self::Ice,
        Self::Fabric,
        Self::Paper,
        Self::Carbon,
        Self::Circuit,
        Self::Checker,
        Self::Stripes,
        Self::Dots,
        Self::Hatch,
        Self::Bricks,
    ];

    #[must_use]
    pub const fn name(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Wood => texts.editor_skin_wood,
            Self::Planks => texts.editor_skin_planks,
            Self::Stone => texts.editor_skin_stone,
            Self::Cobble => texts.editor_skin_cobble,
            Self::Brick => texts.editor_skin_brick,
            Self::Metal => texts.editor_skin_metal,
            Self::Gold => texts.editor_skin_gold,
            Self::Grass => texts.editor_skin_grass,
            Self::Dirt => texts.editor_skin_dirt,
            Self::Sand => texts.editor_skin_sand,
            Self::Leaves => texts.editor_skin_leaves,
            Self::Water => texts.editor_skin_water,
            Self::Lava => texts.editor_skin_lava,
            Self::Ice => texts.editor_skin_ice,
            Self::Fabric => texts.editor_skin_fabric,
            Self::Paper => texts.editor_skin_paper,
            Self::Carbon => texts.editor_skin_carbon,
            Self::Circuit => texts.editor_skin_circuit,
            Self::Checker => texts.editor_skin_checker,
            Self::Stripes => texts.editor_skin_stripes,
            Self::Dots => texts.editor_skin_dots,
            Self::Hatch => texts.editor_skin_hatch,
            Self::Bricks => texts.editor_skin_bricks,
            Self::Photo => texts.editor_skin_photo,
        }
    }

    /// It has the color of the line of its figure, over the one that fills it.
    #[must_use]
    pub const fn is_tinted(self) -> bool {
        matches!(self, Self::Checker | Self::Stripes | Self::Dots | Self::Hatch | Self::Bricks)
    }
}

impl Texture {
    pub const USUAL: f32 = YuragiMotion::HUNDRED;
    pub const SMALLEST: f32 = YuragiCanvas::TEXTURE_LEAST;
    pub const LARGEST: f32 = YuragiCanvas::TEXTURE_MOST;

    #[must_use]
    pub const fn new(skin: Skin) -> Self {
        Self { skin, size: Self::USUAL }
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        (Self::SMALLEST..=Self::LARGEST).contains(&self.size)
    }
}
