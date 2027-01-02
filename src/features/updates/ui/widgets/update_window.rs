use egui::{Context, Ui};

use super::super::state::{UpdateDesk, UpdateStage};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiBrand, YuragiColors, YuragiSizes, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiModal, YuragiNotice, YuragiText, YuragiTone,
};

/// What the person wants to do with a new version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateAction {
    Bring,
    /// From the page of the app, by hand.
    OpenPage,
    Later,
    Restart,
    /// Without it, when it is mandatory.
    Leave,
}

/// Says that there is a new version.
pub struct UpdateWindow;

impl UpdateWindow {
    pub fn show(ctx: &Context, texts: &YuragiTexts, desk: &UpdateDesk) -> Option<UpdateAction> {
        let (action, left) = YuragiModal::show(
            ctx,
            YuragiSizes::DIALOG,
            |ui| words(ui, texts, desk),
            |ui| {
                let mut action = None;
                for (place, (label, value)) in answers(texts, desk).into_iter().enumerate() {
                    let is_main = place == 0;
                    let variant = if is_main {
                        YuragiButtonVariant::Primary
                    } else {
                        YuragiButtonVariant::Secondary
                    };
                    let button = YuragiButton::new(label, variant).show(ui);
                    if button.clicked() {
                        action = Some(value);
                    }
                    // The keyboard starts on the main button.
                    if is_main && ui.memory(|memory| memory.focused().is_none()) {
                        button.request_focus();
                    }
                }
                action
            },
        );
        let can_wait = !desk.is_mandatory() && desk.stage() != UpdateStage::Bringing;
        action.or_else(|| (left && can_wait).then_some(UpdateAction::Later))
    }
}

fn answers<'a>(texts: &'a YuragiTexts, desk: &UpdateDesk) -> Vec<(&'a str, UpdateAction)> {
    let main = match desk.stage() {
        UpdateStage::Quiet | UpdateStage::Bringing => None,
        UpdateStage::Ready => Some((texts.updates_restart, UpdateAction::Restart)),
        UpdateStage::Offered if desk.is_by_hand() => {
            Some((texts.updates_page, UpdateAction::OpenPage))
        }
        UpdateStage::Offered => Some((texts.updates_bring, UpdateAction::Bring)),
    };
    let other = if desk.is_mandatory() {
        Some((texts.updates_leave, UpdateAction::Leave))
    } else {
        // What is on its way only takes a moment.
        let can_wait = desk.stage() != UpdateStage::Bringing;
        can_wait.then_some((texts.updates_later, UpdateAction::Later))
    };
    main.into_iter().chain(other).collect()
}

fn words(ui: &mut Ui, texts: &YuragiTexts, desk: &UpdateDesk) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    let title = if desk.is_mandatory() { texts.updates_mandatory } else { texts.updates_title };
    YuragiText::new(title, YuragiTypography::TITLE_2).show(ui);
    let about = texts.updates_about(&desk.news().version, YuragiBrand::VERSION);
    let now = match desk.stage() {
        UpdateStage::Bringing => texts.updates_bringing,
        UpdateStage::Ready => texts.updates_ready,
        UpdateStage::Quiet | UpdateStage::Offered => &about,
    };
    YuragiText::body(now).color(muted).show(ui);
    if let Some(failure) = desk.failure() {
        YuragiNotice::new(failure.message(texts), YuragiTone::Error).show(ui);
    }
}
