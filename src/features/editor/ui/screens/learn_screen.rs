use egui::{Align, Layout, Ui};

use super::super::super::data::models::Lesson;
use super::super::widgets::{LessonCard, about, lesson_film, lesson_words};
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiPage, YuragiText};

/// The lessons, and what each tool does.
pub struct LearnScreen;

/// What the person asked for. The app decides where it leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnAction {
    Leave,
    Start(Lesson),
}

impl LearnScreen {
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        settings: impl FnOnce(&mut Ui),
    ) -> Option<LearnAction> {
        YuragiPage::show(ui, "learn", |ui| {
            let mut action = None;
            ui.horizontal(|ui| {
                let back = YuragiButton::new(texts.common_back, YuragiButtonVariant::Text);
                if back.icon(YuragiIcons::BACK).show(ui).clicked() {
                    action = Some(LearnAction::Leave);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), settings);
            });
            ui.add_space(YuragiSpacing::GAP_8);
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::new(texts.learn_title, YuragiTypography::TITLE_1).show(ui);
            YuragiText::body(texts.learn_intro).color(muted).show(ui);
            ui.add_space(YuragiSpacing::GAP_16);
            YuragiText::new(texts.learn_lessons, YuragiTypography::TITLE_3).show(ui);
            ui.add_space(YuragiSpacing::GAP_8);
            grid(ui, &Lesson::ALL, |ui, lesson, width| {
                let [name, about] = lesson_words(lesson, texts);
                let said = &texts.learn_said(name, about);
                let film = lesson_film(lesson);
                let card = LessonCard { film, name, about, said, is_button: true };
                if card.show(ui, width).clicked() {
                    action = Some(LearnAction::Start(lesson));
                }
            });
            ui.add_space(YuragiSpacing::GAP_16);
            YuragiText::new(texts.learn_tools, YuragiTypography::TITLE_3).show(ui);
            ui.add_space(YuragiSpacing::GAP_8);
            let tools: Vec<_> = YuragiAction::ALL
                .into_iter()
                .filter_map(|action| Some((action, about(action, texts)?)))
                .collect();
            grid(ui, &tools, |ui, (action, about), width| {
                let keys = YuragiKeys::words(ui.ctx(), &YuragiKeys::now(ui.ctx(), action));
                let name = texts.editor_tip(action.label(texts), &keys);
                let said = &texts.learn_said(&name, about);
                let card = LessonCard { film: action, name: &name, about, said, is_button: false };
                card.show(ui, width);
            });
            action
        })
    }
}

/// As many in each row as they fit.
fn grid<T: Copy>(ui: &mut Ui, all: &[T], mut card: impl FnMut(&mut Ui, T, f32)) {
    let gap = YuragiSpacing::GAP_16;
    let width = ui.available_width();
    let mut columns = 1_u8;
    while f32::from(columns + 1) * (YuragiSizes::LESSON + gap) - gap <= width {
        columns += 1;
    }
    let wide = (width + gap) / f32::from(columns) - gap;
    for row in all.chunks(usize::from(columns)) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for one in row {
                card(ui, *one, wide);
            }
        });
        ui.add_space(YuragiSpacing::GAP_8);
    }
}
