use super::super::super::super::data::models::{Label, TechKind, TechMove};
use crate::core::l10n::YuragiTexts;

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

/// The drawing of each kind, for the ones that have no logo.
pub const fn tech_sign(kind: TechKind) -> Label {
    match kind {
        TechKind::Language => Label::Code,
        TechKind::Framework => Label::Site,
        TechKind::Database => Label::Database,
        TechKind::Server => Label::Server,
        TechKind::Cloud => Label::Cloud,
        TechKind::Container => Label::Container,
        TechKind::Message => Label::Api,
        TechKind::Mobile => Label::Phone,
        TechKind::Ai => Label::Brain,
        TechKind::Tool => Label::Worker,
        TechKind::System => Label::Terminal,
    }
}
