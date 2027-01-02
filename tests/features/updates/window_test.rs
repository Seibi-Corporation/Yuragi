//! What the person sees of a new version, and what each answer does.

use egui::Key;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::errors::Failure;
use yuragi::core::l10n::{AppLanguage, YuragiTexts};
use yuragi::core::theme::YuragiBrand;
use yuragi::features::editor::ShapeKind;
use yuragi::features::updates::{UpdateDesk, UpdateStage};

use crate::helpers::fake_updates::FakeUpdates;
use crate::helpers::{AppHarness, Scene};

const DAY: u64 = 24 * 60 * 60;

fn texts() -> &'static YuragiTexts {
    AppLanguage::English.texts()
}

fn open(updates: &FakeUpdates) -> AppHarness {
    Scene::default().open_with_updates(updates.clone())
}

fn press(harness: &mut AppHarness, label: &str) {
    harness.get_by_label(label).click();
    harness.run();
}

/// The window is asked to close, and here there is none that does it.
fn press_to_close(harness: &mut AppHarness, label: &str) {
    harness.get_by_label(label).click();
    harness.run_steps(4);
}

fn stage(harness: &AppHarness) -> UpdateStage {
    harness.state().updates().stage()
}

#[test]
fn it_waits_until_tomorrow_and_says_it_again() {
    let updates = FakeUpdates::default();
    let mut harness = open(&updates);
    harness.get_by_label(&texts().updates_about("99.0.1", YuragiBrand::VERSION));
    press(&mut harness, texts().updates_later);
    assert!(harness.query_by_label(texts().updates_title).is_none());
    // The same day, nothing. Each day after, again.
    updates.now.set(updates.now.get() + DAY / 2);
    assert_eq!(stage(&open(&updates)), UpdateStage::Quiet);
    for _ in 0..3 {
        updates.now.set(updates.now.get() + DAY);
        let mut harness = open(&updates);
        assert_eq!(stage(&harness), UpdateStage::Offered);
        harness.key_press(Key::Escape);
        harness.run();
        assert_eq!(stage(&harness), UpdateStage::Quiet);
        assert_eq!(stage(&open(&updates)), UpdateStage::Quiet);
    }
}

#[test]
fn an_app_that_stays_open_looks_each_day() {
    let updates = FakeUpdates::default();
    updates.version.replace(YuragiBrand::VERSION.to_owned());
    let mut harness = open(&updates);
    harness.run();
    assert_eq!((updates.looks.get(), stage(&harness)), (1, UpdateStage::Quiet));
    updates.version.replace("99.0.0".to_owned());
    updates.is_mandatory.set(true);
    updates.now.set(updates.now.get() + DAY);
    harness.run();
    assert_eq!((updates.looks.get(), stage(&harness)), (2, UpdateStage::Offered));
    assert!(!harness.state().updates().is_mandatory(), "never in the middle of the work");
}

#[test]
fn a_mandatory_one_has_no_later() {
    let updates = FakeUpdates::default();
    press(&mut open(&updates), texts().updates_later);
    updates.is_mandatory.set(true);
    let mut harness = open(&updates);
    harness.get_by_label(texts().updates_mandatory);
    assert!(harness.query_by_label(texts().updates_later).is_none());
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(stage(&harness), UpdateStage::Offered, "Escape does not take it away");
    press_to_close(&mut harness, texts().updates_leave);
    assert!(harness.state().document().is_closing());
}

#[test]
fn it_is_brought_and_put_in_place_when_the_app_closes() {
    let updates = FakeUpdates::default();
    updates.comes.set(None);
    let mut harness = open(&updates);
    harness.key_press(Key::Enter);
    harness.run();
    harness.get_by_label(texts().updates_bringing);
    updates.comes.set(Some(Err(Failure::NoInternet)));
    harness.run();
    harness.get_by_label(Failure::NoInternet.message(texts()));
    updates.comes.set(Some(Ok(())));
    press(&mut harness, texts().updates_bring);
    harness.get_by_label(texts().updates_ready);
    press_to_close(&mut harness, texts().updates_restart);
    assert!(harness.state().document().is_closing() && !updates.is_installed.get());
    harness.state_mut().finish();
    assert!(updates.is_installed.get());
}

#[test]
fn the_work_is_never_lost_to_an_update() {
    let updates = FakeUpdates::default();
    let mut harness = Scene::default().open_editor();
    harness.state_mut().editor_mut().add_shape(ShapeKind::Ellipse, egui::pos2(0.0, 0.0));
    harness.state_mut().set_updates(UpdateDesk::new(Box::new(updates.clone())));
    harness.run();
    press(&mut harness, texts().updates_bring);
    press(&mut harness, texts().updates_restart);
    assert!(harness.state().document().question().is_some());
    assert!(harness.query_by_label(texts().updates_ready).is_none(), "one question at a time");
    harness.key_press(Key::Escape);
    harness.run();
    harness.state_mut().finish();
    assert!(!updates.is_installed.get(), "the person went on with their work");
    harness.get_by_label(texts().updates_ready);
}

#[test]
fn who_did_not_install_it_goes_to_the_page() {
    let updates = FakeUpdates { can_install: false, ..FakeUpdates::default() };
    let mut harness = open(&updates);
    assert!(harness.query_by_label(texts().updates_bring).is_none());
    press(&mut harness, texts().updates_page);
    assert_eq!(stage(&harness), UpdateStage::Quiet);
}

#[test]
fn an_old_or_strange_version_says_nothing() {
    for version in ["0.0.1", YuragiBrand::VERSION, "soon", ""] {
        let updates = FakeUpdates::default();
        updates.version.replace(version.to_owned());
        assert_eq!(stage(&open(&updates)), UpdateStage::Quiet, "{version}");
    }
}
