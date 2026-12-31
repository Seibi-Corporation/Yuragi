use crate::core::l10n::YuragiTexts;
use serde::{Deserialize, Serialize};

use super::{OwnId, TrickKind};
use crate::core::motion::YuragiCurve;
use crate::core::theme::YuragiMotion;

/// A way to move that is asked by its name. How each one goes is in
/// `services/recipes`, one in each file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Recipe {
    Fade,
    Pop,
    Slide,
    Drop,
    Jelly,
    Pulse,
    Shake,
    Spin,
    Flip,
    Blink,
    Bounce,
    Swing,
    Heartbeat,
    Tada,
    Rise,
    Zoom,
    Whirl,
    Tumble,
    Nod,
    Wobble,
    Float,
    Stretch,
    /// These ones are more than a pose. See `TrickKind`.
    Trick(TrickKind),
    /// Only in the timeline: it is as if a person pressed it.
    Use,
    /// One that a person made. The diagram has its steps.
    Own(OwnId),
}

impl Recipe {
    #[must_use]
    pub const fn name(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Fade => texts.editor_fade,
            Self::Pop => texts.editor_pop,
            Self::Slide => texts.editor_slide,
            Self::Drop => texts.editor_drop,
            Self::Jelly => texts.editor_jelly,
            Self::Pulse => texts.editor_pulse,
            Self::Shake => texts.editor_shake,
            Self::Spin => texts.editor_spin,
            Self::Flip => texts.editor_flip,
            Self::Blink => texts.editor_blink,
            Self::Bounce => texts.motion_bounce_move,
            Self::Swing => texts.motion_swing_move,
            Self::Heartbeat => texts.motion_heartbeat_move,
            Self::Tada => texts.motion_tada_move,
            Self::Rise => texts.motion_rise_move,
            Self::Zoom => texts.motion_zoom_move,
            Self::Whirl => texts.motion_whirl_move,
            Self::Tumble => texts.motion_tumble_move,
            Self::Nod => texts.motion_nod_move,
            Self::Wobble => texts.motion_wobble_move,
            Self::Float => texts.motion_float_move,
            Self::Stretch => texts.motion_stretch_move,
            Self::Trick(kind) => kind.name(texts),
            Self::Use => texts.motion_use_move,
            // Its name is the one that the person gave it.
            Self::Own(_) => texts.editor_curve_own,
        }
    }

    /// The ones that are only a pose, and so can be written in steps.
    pub const POSES: [Self; 22] = [
        Self::Fade,
        Self::Pop,
        Self::Slide,
        Self::Drop,
        Self::Jelly,
        Self::Pulse,
        Self::Shake,
        Self::Spin,
        Self::Flip,
        Self::Blink,
        Self::Bounce,
        Self::Swing,
        Self::Heartbeat,
        Self::Tada,
        Self::Rise,
        Self::Zoom,
        Self::Whirl,
        Self::Tumble,
        Self::Nod,
        Self::Wobble,
        Self::Float,
        Self::Stretch,
    ];

    /// The ones that come with the app.
    pub const ALL: [Self; 48] = [
        Self::Fade,
        Self::Pop,
        Self::Slide,
        Self::Drop,
        Self::Jelly,
        Self::Pulse,
        Self::Shake,
        Self::Spin,
        Self::Flip,
        Self::Blink,
        Self::Bounce,
        Self::Swing,
        Self::Heartbeat,
        Self::Tada,
        Self::Rise,
        Self::Zoom,
        Self::Whirl,
        Self::Tumble,
        Self::Nod,
        Self::Wobble,
        Self::Float,
        Self::Stretch,
        Self::Trick(TrickKind::Draw),
        Self::Trick(TrickKind::Write),
        Self::Trick(TrickKind::Explode),
        Self::Trick(TrickKind::Crumble),
        Self::Trick(TrickKind::Melt),
        Self::Trick(TrickKind::Ripple),
        Self::Trick(TrickKind::Twist),
        Self::Trick(TrickKind::Unroll),
        Self::Trick(TrickKind::Fold),
        Self::Trick(TrickKind::Blinds),
        Self::Trick(TrickKind::Pixels),
        Self::Trick(TrickKind::Evaporate),
        Self::Trick(TrickKind::Wind),
        Self::Trick(TrickKind::Glitch),
        Self::Trick(TrickKind::Sparks),
        Self::Trick(TrickKind::Confetti),
        Self::Trick(TrickKind::Smoke),
        Self::Trick(TrickKind::Dust),
        Self::Trick(TrickKind::Splash),
        Self::Trick(TrickKind::Stars),
        Self::Trick(TrickKind::Bubbles),
        Self::Trick(TrickKind::Ring),
        Self::Trick(TrickKind::Glow),
        Self::Trick(TrickKind::Underline),
        Self::Trick(TrickKind::Circle),
        Self::Trick(TrickKind::Rays),
    ];
}

/// A recipe, how long it takes and how it speeds up.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    pub recipe: Recipe,
    pub seconds: f32,
    #[serde(default)]
    pub curve: YuragiCurve,
    /// How long it waits before it begins.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub delay: f32,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde")]
fn is_zero(delay: &f32) -> bool {
    *delay <= 0.0
}

impl Animation {
    pub const SHORTEST: f32 = YuragiMotion::SHORTEST;
    pub const LONGEST: f32 = YuragiMotion::LONGEST;

    #[must_use]
    pub const fn new(recipe: Recipe, seconds: f32) -> Self {
        Self { recipe, seconds, curve: YuragiCurve::EASE_IN_OUT, delay: 0.0 }
    }

    /// With no curve over the ones of its steps.
    #[must_use]
    pub const fn even(recipe: Recipe, seconds: f32) -> Self {
        Self { recipe, seconds, curve: YuragiCurve::LINEAR, delay: 0.0 }
    }

    /// The same, when the animations of a person have other numbers.
    #[must_use]
    pub fn renumbered(self, find: impl Fn(OwnId) -> OwnId) -> Self {
        let recipe = match self.recipe {
            Recipe::Own(id) => Recipe::Own(find(id)),
            recipe => recipe,
        };
        Self { recipe, ..self }
    }

    #[must_use]
    pub const fn own(&self) -> Option<OwnId> {
        if let Recipe::Own(id) = self.recipe { Some(id) } else { None }
    }

    /// What a file says can be anything.
    #[must_use]
    pub fn is_right(&self) -> bool {
        (Self::SHORTEST..=Self::LONGEST).contains(&self.seconds)
            && (0.0..=Self::LONGEST).contains(&self.delay)
            && self.curve.is_finite()
            && self.curve == self.curve.within_limits()
    }
}
