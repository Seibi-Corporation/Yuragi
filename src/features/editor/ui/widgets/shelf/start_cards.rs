use std::sync::Arc;

use egui::{Align, Context, Id, Layout, Ui};

use super::super::super::super::data::models::{CircuitKind, Diagram, StoryKind, TaleKind};
use super::super::super::super::data::services::TextKind;
use super::super::super::state::{DocumentAction, DocumentState};
use super::super::fields::state_fields::template;
use super::super::names::story_names::story_name;
use super::super::panels::circuits_panel::drawn;
use super::super::windows::from_text_window::sample;
use super::big_card::BigCard;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiText};

/// The last diagrams, and some that are made, to start with something.
pub struct StartCards;

/// A diagram that is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Start {
    Flow,
    Data,
    Talk,
    Web,
    Sorting,
    Circuit,
}

const WEB: StoryKind = StoryKind::Tale(TaleKind::Http);

impl Start {
    const ALL: [Self; 6] =
        [Self::Flow, Self::Data, Self::Talk, Self::Web, Self::Sorting, Self::Circuit];

    fn name(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Flow => texts.welcome_start_flow,
            Self::Data => texts.welcome_start_data,
            Self::Talk => texts.welcome_start_talk,
            Self::Web => story_name(WEB, texts),
            Self::Sorting => story_name(StoryKind::Bubble, texts),
            Self::Circuit => texts.welcome_start_circuit,
        }
    }

    const fn about(self, texts: &YuragiTexts) -> &'static str {
        match self {
            Self::Flow => texts.chips_panel_shapes,
            Self::Data | Self::Talk => texts.uml_panel,
            Self::Web | Self::Sorting => texts.stories_panel,
            Self::Circuit => texts.circuits_panel,
        }
    }

    /// Each one is made only once in each language.
    fn content(self, ctx: &Context, texts: &YuragiTexts) -> Arc<Diagram> {
        let id = Id::unique(("yuragi_start", self, texts.welcome_starts));
        if let Some(made) = ctx.data(|data| data.get_temp::<Arc<Diagram>>(id)) {
            return made;
        }
        let read = |kind: TextKind| Arc::new(kind.read(sample(kind, texts)).unwrap_or_default());
        let made = match self {
            Self::Flow => read(TextKind::Flow),
            Self::Data => read(TextKind::Entity),
            Self::Talk => read(TextKind::Sequence),
            Self::Web => Arc::new(template(WEB, texts)),
            Self::Sorting => Arc::new(template(StoryKind::Bubble, texts)),
            Self::Circuit => drawn(ctx, CircuitKind::FullAdder).unwrap_or_default(),
        };
        ctx.data_mut(|data| data.insert_temp(id, Arc::clone(&made)));
        made
    }
}

impl StartCards {
    /// What the person chose.
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        document: &mut DocumentState,
    ) -> Option<DocumentAction> {
        // One in each picture, so the screen comes at once.
        if document.look_at_recents() {
            ui.ctx().request_repaint();
        }
        let mut action = None;
        let recents: Vec<_> = document
            .recents()
            .map(|recent| {
                let content = recent.content().map(Arc::clone).unwrap_or_default();
                (recent.path.clone(), recent.name(), recent.folder(), content)
            })
            .collect();
        if !recents.is_empty() {
            ui.horizontal(|ui| {
                YuragiText::new(texts.welcome_recents, YuragiTypography::TITLE_3).show(ui);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let forget = YuragiButton::new(texts.welcome_forget, YuragiButtonVariant::Text);
                    if forget.show(ui).clicked() {
                        document.forget_recents();
                    }
                });
            });
            ui.add_space(YuragiSpacing::GAP_8);
            let labels: Vec<_> = recents
                .iter()
                .map(|(_, name, folder, _)| texts.library_open_named(name, folder))
                .collect();
            let cards: Vec<_> = recents
                .iter()
                .zip(&labels)
                .map(|((_, name, about, content), label)| BigCard { name, about, label, content })
                .collect();
            if let Some(index) = ui.push_id("recents", |ui| BigCard::grid(ui, &cards)).inner {
                action = Some(DocumentAction::OpenFile(recents[index].0.clone()));
            }
            ui.add_space(YuragiSpacing::GAP_24);
        }
        YuragiText::new(texts.welcome_starts, YuragiTypography::TITLE_3).show(ui);
        ui.add_space(YuragiSpacing::GAP_8);
        let made = Start::ALL.map(|start| start.content(ui.ctx(), texts));
        let labels =
            Start::ALL.map(|start| texts.library_open_named(start.name(texts), start.about(texts)));
        let cards: Vec<_> = Start::ALL
            .iter()
            .enumerate()
            .map(|(index, start)| BigCard {
                name: start.name(texts),
                about: start.about(texts),
                label: &labels[index],
                content: &made[index],
            })
            .collect();
        if let Some(index) = ui.push_id("starts", |ui| BigCard::grid(ui, &cards)).inner {
            action = Some(DocumentAction::Begin(Arc::clone(&made[index])));
        }
        action
    }
}
