use super::super::super::data::models::{TechKind, TechMove};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiIcon, YuragiIcons, YuragiSwatch};

pub const fn tech_kind_name(kind: TechKind, texts: &YuragiTexts) -> &'static str {
    match kind {
        TechKind::Language => texts.techs_kind_language,
        TechKind::Framework => texts.techs_kind_framework,
        TechKind::Database => texts.techs_kind_database,
        TechKind::Server => texts.techs_kind_server,
        TechKind::Cloud => texts.techs_kind_cloud,
        TechKind::Container => texts.techs_kind_container,
        TechKind::Message => texts.techs_kind_message,
        TechKind::Mobile => texts.techs_kind_mobile,
        TechKind::Ai => texts.techs_kind_ai,
        TechKind::Tool => texts.techs_kind_tool,
        TechKind::System => texts.techs_kind_system,
    }
}

pub const fn tech_move_name(movement: TechMove, texts: &YuragiTexts) -> &'static str {
    match movement {
        TechMove::Float => texts.techs_move_float,
        TechMove::Beat => texts.techs_move_beat,
        TechMove::Orbit => texts.techs_move_orbit,
        TechMove::Waves => texts.techs_move_waves,
        TechMove::Bounce => texts.techs_move_bounce,
        TechMove::Still => texts.techs_move_still,
    }
}

/// The sign of each kind, and its color.
pub const fn tech_sign(kind: TechKind) -> (YuragiIcon, YuragiSwatch) {
    match kind {
        TechKind::Language => (YuragiIcons::TECH_LANGUAGE, YuragiSwatch::Amber),
        TechKind::Framework => (YuragiIcons::TECH_FRAMEWORK, YuragiSwatch::Vermilion),
        TechKind::Database => (YuragiIcons::TECH_DATABASE, YuragiSwatch::Green),
        TechKind::Server => (YuragiIcons::TECH_SERVER, YuragiSwatch::Blue),
        TechKind::Cloud => (YuragiIcons::TECH_CLOUD, YuragiSwatch::Blue),
        TechKind::Container => (YuragiIcons::TECH_CONTAINER, YuragiSwatch::Blue),
        TechKind::Message => (YuragiIcons::TECH_MESSAGE, YuragiSwatch::Crimson),
        TechKind::Mobile => (YuragiIcons::TECH_MOBILE, YuragiSwatch::Green),
        TechKind::Ai => (YuragiIcons::TECH_AI, YuragiSwatch::Crimson),
        TechKind::Tool => (YuragiIcons::TECH_TOOL, YuragiSwatch::Amber),
        TechKind::System => (YuragiIcons::TECH_SYSTEM, YuragiSwatch::Ink),
    }
}
