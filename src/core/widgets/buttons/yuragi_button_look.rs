use egui::{Color32, Response, Stroke};

use crate::core::theme::{YuragiBorders, YuragiColors, YuragiFill};

/// How important the action of a button is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YuragiButtonVariant {
    /// The main action. One per panel.
    Primary,
    /// Starts something that moves: preview, animate, test.
    Accent,
    /// The other option.
    Secondary,
    /// Low emphasis.
    Text,
    /// Deletes something.
    Destructive,
}

/// The colors of a button in its current state.
pub(super) struct YuragiButtonLook {
    pub fill: Color32,
    pub text: Color32,
    pub border: Stroke,
}

impl YuragiButtonLook {
    pub fn new(
        variant: YuragiButtonVariant,
        colors: &YuragiColors,
        response: &Response,
        enabled: bool,
    ) -> Self {
        let border = Stroke::new(YuragiBorders::THIN, colors.border);
        if !enabled {
            return Self::disabled(variant, colors);
        }
        let solid = |fill: YuragiFill| Self {
            fill: pick(response, fill.rest, fill.hover, fill.pressed),
            text: fill.text,
            border: Stroke::NONE,
        };
        let open = |rest, border| Self {
            fill: pick(response, rest, colors.hover, colors.pressed),
            text: colors.text,
            border,
        };
        match variant {
            YuragiButtonVariant::Primary => solid(colors.primary),
            YuragiButtonVariant::Accent => solid(colors.accent),
            YuragiButtonVariant::Destructive => solid(colors.danger),
            YuragiButtonVariant::Secondary => open(colors.surface, border),
            YuragiButtonVariant::Text => open(Color32::TRANSPARENT, Stroke::NONE),
        }
    }

    fn disabled(variant: YuragiButtonVariant, colors: &YuragiColors) -> Self {
        let is_text = variant == YuragiButtonVariant::Text;
        Self {
            fill: if is_text { Color32::TRANSPARENT } else { colors.disabled_fill },
            text: colors.disabled_text,
            border: Stroke::NONE,
        }
    }
}

fn pick(response: &Response, rest: Color32, hover: Color32, pressed: Color32) -> Color32 {
    if response.is_pointer_button_down_on() {
        pressed
    } else if response.hovered() {
        hover
    } else {
        rest
    }
}
