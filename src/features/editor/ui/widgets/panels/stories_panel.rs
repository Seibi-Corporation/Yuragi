use egui::Ui;

use super::super::super::super::data::models::{StoryKind, TaleKind};
use super::super::super::state::{EditorState, NewObject};
use super::super::fields::state_fields::template;
use super::super::names::story_names::story_name;
use super::panel_tile::PanelTile;
use super::shapes_panel::answer;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiSpacing, YuragiTypography};
use crate::core::widgets::YuragiText;

/// Computing, told with movement.
pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let tales = |kinds: &[TaleKind]| kinds.iter().copied().map(StoryKind::Tale).collect();
    let data: Vec<StoryKind> = tales(&TaleKind::DATA);
    let groups: [(&str, Vec<StoryKind>); 10] = [
        (texts.stories_sorting, StoryKind::SORTING.to_vec()),
        (texts.stories_finding, StoryKind::FINDING.to_vec()),
        (texts.stories_keeping, StoryKind::KEEPING.to_vec()),
        (texts.stories_walking, StoryKind::WALKING.to_vec()),
        (texts.stories_solving, StoryKind::SOLVING.to_vec()),
        (texts.tales_group_web, tales(&TaleKind::WEB)),
        (texts.tales_group_servers, tales(&TaleKind::SERVERS)),
        (texts.tales_group_data, StoryKind::ROWS.into_iter().chain(data).collect()),
        (texts.tales_group_frameworks, tales(&TaleKind::FRAMEWORKS)),
        (texts.stories_working, StoryKind::WORKING.to_vec()),
    ];
    for (title, kinds) in groups {
        YuragiText::new(title, YuragiTypography::LABEL).show(ui);
        PanelTile::grid(ui, |ui| {
            for kind in kinds {
                let response = PanelTile::story(ui, kind, story_name(kind, texts));
                // A system opens in its pieces. The ones that count with numbers keep
                // their card, where the person writes them.
                answer(ui, &response, state, || match kind {
                    StoryKind::Tale(_) => NewObject::Widget(template(kind, texts)),
                    _ => NewObject::Story(kind),
                });
            }
        });
        ui.add_space(YuragiSpacing::GAP_12);
    }
}
