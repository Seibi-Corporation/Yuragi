use egui::{Align, Context, EventFilter, Layout, Response, Ui};

use super::super::state::{Doubt, SettingsState};
use crate::core::l10n::{YuragiSearch, YuragiTexts};
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiIconButton, YuragiModal, YuragiNotice, YuragiText,
    YuragiTextField, YuragiTone,
};

/// Every shortcut, to see it and to change it.
pub struct ShortcutsEditor;

/// What the person did with a shortcut.
enum Asked {
    Wait(YuragiAction),
    First(YuragiAction),
}

impl ShortcutsEditor {
    pub fn show(ctx: &Context, state: &mut SettingsState) {
        if state.shortcuts().is_none() {
            return;
        }
        let texts = state.language().texts();
        let is_changed = !state.keys().is_empty();
        let list = |ui: &mut Ui| content(ui, texts, state);
        let ((done, all), left) = YuragiModal::show(ctx, YuragiSizes::SHORTCUTS, list, |ui| {
            let done = YuragiButton::new(texts.settings_done, YuragiButtonVariant::Primary);
            let all = YuragiButton::new(texts.settings_first_all, YuragiButtonVariant::Text);
            (done.show(ui).clicked(), all.enabled(is_changed).show(ui).clicked())
        });
        if all {
            state.change_keys(|keys| *keys = Default::default());
        }
        if done || left {
            state.shortcuts = None;
        }
    }
}

fn content(ui: &mut Ui, texts: &YuragiTexts, state: &mut SettingsState) {
    // Before anything else sees the keys.
    state.listen(ui);
    let muted = YuragiColors::of(ui.ctx()).muted;
    ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
    YuragiText::new(texts.settings_shortcuts, YuragiTypography::TITLE_2).show(ui);
    YuragiText::body(texts.settings_shortcuts_hint).color(muted).show(ui);
    let Some(open) = &mut state.shortcuts else { return };
    YuragiTextField::new(texts.settings_search).show(ui, &mut open.search);
    let search = open.search.clone();
    let doubt = open.doubt;

    let mut asked = None;
    let mut is_empty = true;
    for action in YuragiAction::ALL {
        let keys = YuragiKeys::words(ui.ctx(), &state.keys().of(action));
        let label = action.label(texts);
        let is_found = [label, &keys].iter().any(|text| YuragiSearch::finds(text, &search));
        if !is_found {
            continue;
        }
        is_empty = false;
        asked = row(ui, texts, state, action, &keys).or(asked);
        // Under the one it speaks of.
        let is_here = match doubt {
            Some(Doubt::Taken { action: other, .. } | Doubt::Refused { action: other, .. }) => {
                other == action
            }
            None => false,
        };
        if let Some(doubt) = doubt.filter(|_| is_here) {
            let place = ui.scope(|ui| explain(ui, texts, state, doubt)).response;
            if let Some(open) = &mut state.shortcuts
                && std::mem::take(&mut open.is_new)
            {
                place.scroll_to_me(None);
            }
        }
    }
    if is_empty {
        YuragiText::body(texts.settings_no_results).color(muted).show(ui);
    }
    YuragiText::new(texts.settings_fixed, YuragiTypography::CAPTION).color(muted).show(ui);

    match asked {
        Some(Asked::Wait(action)) => {
            if let Some(open) = &mut state.shortcuts {
                open.waiting = Some(action);
                open.doubt = None;
            }
        }
        Some(Asked::First(action)) => state.assign(action, action.first_keys()),
        None => {}
    }
}

fn row(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &SettingsState,
    action: YuragiAction,
    keys: &str,
) -> Option<Asked> {
    let is_waiting = state.shortcuts().is_some_and(|open| open.waiting == Some(action));
    let label = action.label(texts);
    let mut asked = None;
    ui.horizontal(|ui| {
        ui.set_min_height(YuragiSizes::CONTROL);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let words = if is_waiting { texts.settings_press } else { keys };
            let variant = if is_waiting {
                YuragiButtonVariant::Accent
            } else {
                YuragiButtonVariant::Secondary
            };
            let button = YuragiButton::new(words, variant).show(ui);
            if !is_waiting {
                let name = texts.settings_keys_of(label, keys);
                ui.ctx().accesskit_node_builder(button.id, |node| node.set_label(name));
            }
            hold(ui, &button, is_waiting);
            if button.clicked() {
                asked = Some(Asked::Wait(action));
            }
            if state.keys().is_changed(action) {
                let back = YuragiIconButton::new(YuragiIcons::UNDO, texts.settings_first_one);
                if back.show(ui).clicked() {
                    asked = Some(Asked::First(action));
                }
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                YuragiText::body(label).truncated().show(ui);
            });
        });
    });
    asked
}

/// While it waits, no key moves the keyboard to another place.
fn hold(ui: &Ui, button: &Response, is_waiting: bool) {
    if is_waiting {
        button.request_focus();
        let filter =
            EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(button.id, filter));
    }
}

/// Why the keys were not taken, and what can be done.
fn explain(ui: &mut Ui, texts: &YuragiTexts, state: &mut SettingsState, doubt: Doubt) {
    let written = |keys| YuragiKeys::words(ui.ctx(), &keys);
    let (action, message, by) = match doubt {
        Doubt::Refused { action, keys } => (action, texts.settings_not_those(&written(keys)), None),
        Doubt::Taken { action, keys, by } => {
            (action, texts.settings_taken(&written(keys), by.label(texts)), Some(by))
        }
    };
    YuragiNotice::new(&message, YuragiTone::Warning).show(ui);
    let exchange = YuragiButton::new(texts.settings_exchange, YuragiButtonVariant::Secondary);
    if let Some(by) = by
        && exchange.show(ui).clicked()
    {
        state.change_keys(|all| all.exchange(action, by));
        if let Some(open) = &mut state.shortcuts {
            open.doubt = None;
        }
    }
}
