use egui::Vec2;
use serde::{Deserialize, Serialize};

use crate::core::l10n::YuragiTexts;

/// A movement that is more than a place, a size and a turn: the figure breaks,
/// is drawn, or something comes out of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrickKind {
    /// Its line first, as with a pen.
    Draw,
    Write,
    Explode,
    Crumble,
    Melt,
    Ripple,
    Twist,
    Unroll,
    Fold,
    Blinds,
    Pixels,
    Evaporate,
    Wind,
    Glitch,
    Sparks,
    Confetti,
    Smoke,
    Dust,
    Splash,
    Stars,
    Bubbles,
    Ring,
    Glow,
    Underline,
    Circle,
    Rays,
}

/// The kinds, by what they do to the figure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrickWay {
    Draw,
    Write,
    /// It is cut in pieces, or bent.
    Pieces,
    /// The figure stays as it is, and something comes out of it.
    Particles,
    /// The same, with a mark over it.
    Mark,
}

impl TrickKind {
    pub const ALL: [Self; 26] = [
        Self::Draw,
        Self::Write,
        Self::Explode,
        Self::Crumble,
        Self::Melt,
        Self::Ripple,
        Self::Twist,
        Self::Unroll,
        Self::Fold,
        Self::Blinds,
        Self::Pixels,
        Self::Evaporate,
        Self::Wind,
        Self::Glitch,
        Self::Sparks,
        Self::Confetti,
        Self::Smoke,
        Self::Dust,
        Self::Splash,
        Self::Stars,
        Self::Bubbles,
        Self::Ring,
        Self::Glow,
        Self::Underline,
        Self::Circle,
        Self::Rays,
    ];

    #[must_use]
    pub const fn name(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Draw => texts.motion_draw_move,
            Self::Write => texts.motion_write_move,
            Self::Explode => texts.motion_explode_move,
            Self::Crumble => texts.motion_crumble_move,
            Self::Melt => texts.motion_melt_move,
            Self::Ripple => texts.motion_ripple_move,
            Self::Twist => texts.motion_twist_move,
            Self::Unroll => texts.motion_unroll_move,
            Self::Fold => texts.motion_fold_move,
            Self::Blinds => texts.motion_blinds_move,
            Self::Pixels => texts.motion_pixels_move,
            Self::Evaporate => texts.motion_evaporate_move,
            Self::Wind => texts.motion_wind_move,
            Self::Glitch => texts.motion_glitch_move,
            Self::Sparks => texts.motion_sparks_move,
            Self::Confetti => texts.motion_confetti_move,
            Self::Smoke => texts.motion_smoke_move,
            Self::Dust => texts.motion_dust_move,
            Self::Splash => texts.motion_splash_move,
            Self::Stars => texts.motion_stars_move,
            Self::Bubbles => texts.motion_bubbles_move,
            Self::Ring => texts.motion_ring_move,
            Self::Glow => texts.motion_glow_move,
            Self::Underline => texts.motion_underline_move,
            Self::Circle => texts.motion_circle_move,
            Self::Rays => texts.motion_rays_move,
        }
    }

    #[must_use]
    pub const fn way(self) -> TrickWay {
        match self {
            Self::Draw => TrickWay::Draw,
            Self::Write => TrickWay::Write,
            Self::Explode
            | Self::Crumble
            | Self::Melt
            | Self::Ripple
            | Self::Twist
            | Self::Unroll
            | Self::Fold
            | Self::Blinds
            | Self::Pixels
            | Self::Evaporate
            | Self::Wind
            | Self::Glitch => TrickWay::Pieces,
            Self::Sparks
            | Self::Confetti
            | Self::Smoke
            | Self::Dust
            | Self::Splash
            | Self::Stars
            | Self::Bubbles => TrickWay::Particles,
            Self::Ring | Self::Glow | Self::Underline | Self::Circle | Self::Rays => TrickWay::Mark,
        }
    }

    /// The figure is there from the first moment, so it always goes forward.
    #[must_use]
    pub const fn is_over(self) -> bool {
        matches!(self.way(), TrickWay::Particles | TrickWay::Mark)
    }
}

/// One of them at a moment, from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trick {
    pub kind: TrickKind,
    pub done: f32,
    /// When several do it as one.
    pub whole: Option<Whole>,
}

/// The box of the ones that move as one, seen from one of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Whole {
    /// From the middle of that one to the middle of all.
    pub arm: Vec2,
    pub size: Vec2,
}
