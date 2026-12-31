use serde::{Deserialize, Serialize};

use super::Sound;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::YuragiMotion;

/// A short sound that answers to something: one that comes with the app, or one
/// that the diagram carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Noise {
    Ready(ReadyNoise),
    Own(NoiseId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NoiseId(pub u32);

/// The ones that come with the app. How each one is made is in
/// `services/noise_maker.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadyNoise {
    Click,
    Clack,
    Tick,
    Pop,
    Ding,
    Whoosh,
    Drop,
    Boom,
    Zap,
    Slide,
    Magic,
    Success,
    Wrong,
    Typing,
    Steam,
    Motor,
}

impl ReadyNoise {
    pub const ALL: [Self; 16] = [
        Self::Click,
        Self::Clack,
        Self::Tick,
        Self::Pop,
        Self::Ding,
        Self::Whoosh,
        Self::Drop,
        Self::Boom,
        Self::Zap,
        Self::Slide,
        Self::Magic,
        Self::Success,
        Self::Wrong,
        Self::Typing,
        Self::Steam,
        Self::Motor,
    ];

    #[must_use]
    pub const fn name(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Click => texts.motion_click_noise,
            Self::Clack => texts.motion_clack_noise,
            Self::Tick => texts.motion_tick_noise,
            Self::Pop => texts.motion_pop_noise,
            Self::Ding => texts.motion_ding_noise,
            Self::Whoosh => texts.motion_whoosh_noise,
            Self::Drop => texts.motion_drop_noise,
            Self::Boom => texts.motion_boom_noise,
            Self::Zap => texts.motion_zap_noise,
            Self::Slide => texts.motion_slide_noise,
            Self::Magic => texts.motion_magic_noise,
            Self::Success => texts.motion_success_noise,
            Self::Wrong => texts.motion_wrong_noise,
            Self::Typing => texts.motion_typing_noise,
            Self::Steam => texts.motion_steam_noise,
            Self::Motor => texts.motion_motor_noise,
        }
    }
}

/// A sound of a person that some rule uses.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptNoise {
    pub name: String,
    pub sound: Sound,
}

impl Noise {
    /// As it came, and the loudest that it can be, in parts of a hundred.
    pub const VOLUME: f32 = YuragiMotion::HUNDRED;
    pub const LOUDEST: f32 = YuragiMotion::HUNDRED * 2.0;
}
