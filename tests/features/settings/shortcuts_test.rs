use egui::{Event, Key, KeyboardShortcut, Modifiers};
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::{AppLanguage, YuragiTexts};
use yuragi::core::shortcuts::{YuragiAction, YuragiKeys};
use yuragi::features::settings::{Doubt, SettingsState};

use crate::helpers::fake_settings::FakeSettings;
use crate::helpers::{AppHarness, Scene};

fn texts() -> &'static YuragiTexts {
    AppLanguage::English.texts()
}

const fn command(key: Key) -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND, key)
}

fn wait_for(harness: &mut AppHarness, action: YuragiAction) {
    let keys = harness.ctx.format_shortcut(&harness.state().settings().keys().of(action));
    let name = texts().settings_keys_of(action.label(texts()), &keys);
    harness.get_by_label(&name).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().settings().shortcuts().unwrap().waiting, Some(action));
}

#[test]
fn no_two_actions_start_with_the_same_keys() {
    let keys = YuragiKeys::default();
    for action in YuragiAction::ALL {
        let own = action.first_keys();
        assert!(YuragiKeys::can_be_used(&own), "{action:?}");
        assert_eq!(keys.user_of(action, &own), None, "{action:?}");
        if let Some(other) = action.other_keys() {
            assert_eq!(keys.user_of(action, &other), None, "{action:?}");
        }
    }
}

#[test]
fn new_keys_work_at_once_and_the_old_ones_do_not() {
    let mut harness = Scene::default().open_sample();
    harness.key_press(Key::F1);
    harness.run();
    wait_for(&mut harness, YuragiAction::Test);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::J);
    harness.run();
    assert_eq!(harness.state().settings().keys().of(YuragiAction::Test), command(Key::J));
    harness.get_by_label(texts().settings_done).click();
    harness.run();
    harness.key_press(Key::F5);
    harness.run();
    assert!(harness.state().editor().player().is_none(), "the old ones rest");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::J);
    harness.run();
    assert!(harness.state().editor().player().is_some());
}

#[test]
fn while_it_waits_the_keys_do_nothing_else() {
    let mut harness = Scene::default().open_sample();
    harness.state_mut().editor_mut().select_all();
    harness.key_press(Key::F1);
    harness.run();
    wait_for(&mut harness, YuragiAction::Fit);
    harness.key_press(Key::Delete);
    harness.run();
    assert_eq!(harness.state().editor().diagram().shapes().len(), 4, "nothing was deleted");
    let open = harness.state().settings().shortcuts().unwrap();
    assert!(matches!(open.doubt, Some(Doubt::Taken { by: YuragiAction::Delete, .. })));
    harness.get_by_label(texts().settings_exchange).click();
    harness.run();
    let keys = harness.state().settings().keys();
    assert_eq!(keys.of(YuragiAction::Fit), YuragiAction::Delete.first_keys());
    assert_eq!(keys.of(YuragiAction::Delete), YuragiAction::Fit.first_keys());
    harness.get_by_label(texts().settings_first_all).click();
    harness.run();
    assert!(harness.state().settings().keys().is_empty());
}

#[test]
fn escape_leaves_the_keys_as_they_were_and_the_panel_open() {
    let mut harness = Scene::default().open_shortcuts();
    wait_for(&mut harness, YuragiAction::Save);
    harness.key_press(Key::Escape);
    harness.run();
    let open = harness.state().settings().shortcuts().expect("it is still open");
    assert_eq!((open.waiting, open.doubt), (None, None));
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.state().settings().shortcuts().is_none());
}

#[test]
fn some_keys_are_refused() {
    let mut harness = Scene::default().open_shortcuts();
    for event_or_key in [Err(Event::Copy), Ok(Key::B), Ok(Key::Tab), Ok(Key::ArrowDown)] {
        wait_for(&mut harness, YuragiAction::Save);
        match event_or_key {
            Ok(key) => harness.key_press(key),
            Err(event) => harness.event(event),
        }
        harness.run();
        let open = harness.state().settings().shortcuts().unwrap();
        assert!(matches!(open.doubt, Some(Doubt::Refused { .. })), "{:?}", open.doubt);
        assert!(harness.state().settings().keys().is_empty());
    }
}

#[test]
fn the_search_finds_names_and_keys() {
    let mut harness = Scene::default().open_shortcuts();
    let search =
        harness.get_by_role_and_label(egui::accesskit::Role::TextInput, texts().settings_search);
    search.focus();
    harness.run();
    let search =
        harness.get_by_role_and_label(egui::accesskit::Role::TextInput, texts().settings_search);
    search.type_text("undo");
    harness.run();
    let name = |action: YuragiAction| {
        let keys = harness.ctx.format_shortcut(&action.first_keys());
        texts().settings_keys_of(action.label(texts()), &keys)
    };
    assert!(harness.query_by_label(&name(YuragiAction::Undo)).is_some());
    assert!(harness.query_by_label(&name(YuragiAction::Save)).is_none());
}

#[test]
fn they_are_kept_and_what_makes_no_sense_is_left_out() {
    let repository = FakeSettings::default();
    let mut state = SettingsState::load(Box::new(repository.clone()));
    state.change_keys(|keys| keys.set(YuragiAction::Save, command(Key::J)));
    let text = serde_json::to_string(&*repository.stored.borrow()).unwrap();
    let state = SettingsState::load(Box::new(repository));
    assert_eq!(state.keys().of(YuragiAction::Save), command(Key::J));

    let odd = text.replace("\"J\"", "\"Nothing\"");
    let settings = serde_json::from_str(&odd).unwrap();
    let state = SettingsState::load(Box::new(FakeSettings::with(settings)));
    assert!(state.keys().is_empty(), "a key that does not exist");
    let odd = text.replace("\"save\"", "\"fly\"");
    let settings = serde_json::from_str(&odd).unwrap();
    let state = SettingsState::load(Box::new(FakeSettings::with(settings)));
    assert!(state.keys().is_empty(), "an action of another version");
}

#[test]
fn ctrl_shift_s_is_not_ctrl_s() {
    let mut harness = Scene::default().open_sample();
    let with_shift = Modifiers::COMMAND | Modifiers::SHIFT;
    harness.key_press_modifiers(with_shift, Key::Z);
    harness.run();
    assert_eq!(harness.state().editor().diagram().shapes().len(), 4, "redo is not undo");
    harness.key_press_modifiers(with_shift, Key::Plus);
    harness.run();
    assert!(harness.state().editor().camera.zoom() > 1.0, "a sign can need Shift");
}
