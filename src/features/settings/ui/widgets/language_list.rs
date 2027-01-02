use egui::{Id, Key, Rect, Ui};

use super::super::state::SettingsState;
use crate::core::l10n::{AppLanguage, YuragiSearch};
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{
    YuragiFlagView, YuragiIconButton, YuragiMenu, YuragiMenuRow, YuragiText, YuragiTextField,
};

/// All the languages, each one with its flag, and a field to find them.
pub struct LanguageList;

impl LanguageList {
    /// A button with the flag of the one in use, that opens the list.
    pub fn show_button(ui: &mut Ui, state: &mut SettingsState) {
        let language = state.language();
        let label = language.texts().settings_language_now(language.own_name());
        let paint = |ui: &Ui, place: Rect| flag(ui, place, language);
        let button = YuragiIconButton::new(YuragiIcons::LANGUAGE, &label);
        let button = button.picture(&paint).outlined().show(ui);
        let id = Id::unique("yuragi_language_words");
        if button.clicked() {
            // Each time it starts with all of them, ready to write.
            ui.data_mut(|data| data.insert_temp(id, (String::new(), true)));
        }
        YuragiMenu::show_wide(&button, YuragiSizes::LANGUAGES, |ui| {
            if Self::list(ui, state, id) {
                YuragiMenu::close(&button);
            }
        });
    }

    /// Folded in a row, for a menu that has other things.
    pub fn show_folded(ui: &mut Ui, state: &mut SettingsState) {
        let language = state.language();
        let texts = language.texts();
        let id = Id::unique("yuragi_languages_open");
        let is_open = ui.data(|data| data.get_temp(id)).unwrap_or(false);
        YuragiText::new(texts.settings_language, YuragiTypography::LABEL).show(ui);
        let paint = |ui: &Ui, place: Rect| flag(ui, place, language);
        let label = texts.settings_language_now(language.own_name());
        let row = YuragiMenuRow::new(language.own_name()).said(&label).picture(&paint);
        let words = Id::unique("yuragi_language_words_folded");
        if row.open(is_open).show(ui).clicked() {
            ui.data_mut(|data| {
                data.insert_temp(id, !is_open);
                data.insert_temp(words, (String::new(), !is_open));
            });
        }
        if is_open && Self::list(ui, state, words) {
            ui.data_mut(|data| data.insert_temp(id, false));
        }
    }

    /// Says if one was chosen. `id` keeps what the person writes.
    fn list(ui: &mut Ui, state: &mut SettingsState, id: Id) -> bool {
        let texts = state.language().texts();
        let (mut words, is_new) =
            ui.data(|data| data.get_temp::<(String, bool)>(id)).unwrap_or_default();
        let field = YuragiTextField::new(texts.settings_language_find).show(ui, &mut words);
        // The first picture of a menu only measures it, and would lose the focus.
        let waits = is_new && !field.has_focus();
        if waits {
            field.request_focus();
            ui.ctx().request_repaint();
        }
        let found = found(state.language(), &words);
        ui.data_mut(|data| data.insert_temp(id, (words, waits)));
        ui.add_space(YuragiSpacing::GAP_4);
        ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_4;
        let by_enter = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        let mut chosen = found.first().filter(|_| by_enter).copied();
        for language in &found {
            let paint = |ui: &Ui, place: Rect| flag(ui, place, *language);
            // Also when both are written the same, or it looks as if one were missing.
            // Some have two names, to find them by any: the first is enough here.
            let note = language.name_in(texts).split(',').next().unwrap_or_default();
            let row = YuragiMenuRow::new(language.own_name()).note(note).picture(&paint);
            let row = row.selected(*language == state.language());
            if ui.push_id(language.code(), |ui| row.show(ui)).inner.clicked() {
                chosen = Some(*language);
            }
        }
        if found.is_empty() {
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::body(texts.settings_language_none).color(muted).show(ui);
        }
        if let Some(language) = chosen {
            state.set_language(language);
        }
        chosen.is_some()
    }
}

/// By its own name, by the one in the language in use, or by its short name.
/// Without words, all of them, with the one in use first.
fn found(now: AppLanguage, words: &str) -> Vec<AppLanguage> {
    let texts = now.texts();
    let words = words.trim();
    let names = |one: &AppLanguage| {
        [one.own_name(), one.name_in(texts), one.name_in(AppLanguage::English.texts()), one.code()]
    };
    let mut ranked: Vec<_> = AppLanguage::ALL
        .into_iter()
        .filter_map(|one| {
            let ranks = names(&one).into_iter().filter_map(|name| YuragiSearch::rank(name, words));
            Some((if words.is_empty() { usize::from(one != now) } else { ranks.min()? }, one))
        })
        .collect();
    ranked.sort_by_key(|(rank, _)| *rank);
    ranked.into_iter().map(|(_, one)| one).collect()
}

fn flag(ui: &Ui, place: Rect, language: AppLanguage) {
    let border = YuragiColors::of(ui.ctx()).border;
    YuragiFlagView::paint(ui.painter(), language.flag(), place, border);
}
