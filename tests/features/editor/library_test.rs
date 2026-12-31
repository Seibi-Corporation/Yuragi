//! The page of the widgets: find, try, name, use and share.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable as _;
use yuragi::app::AppScreen;
use yuragi::core::l10n::{AppLanguage, YuragiSearch, YuragiTexts};
use yuragi::features::editor::{Library, LibraryNotice, LibraryState};

use crate::helpers::fake_files::FakeFiles;
use crate::helpers::fake_widgets::FakeWidgets;
use crate::helpers::sample_library::{open_card, sample_library};
use crate::helpers::{AppHarness, Scene};

fn texts() -> &'static YuragiTexts {
    AppLanguage::English.texts()
}

fn press(harness: &mut AppHarness, label: &str) {
    harness.get_by_label(label).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
}

fn field<'a>(harness: &'a AppHarness, label: &'a str) -> egui_kittest::Node<'a> {
    harness.get_by_role_and_label(Role::TextInput, label)
}

fn cards(harness: &AppHarness) -> usize {
    let names = sample_library().widgets.into_iter().map(|widget| widget.name + ",");
    names.filter(|name| harness.query_by_label_contains(name).is_some()).count()
}

#[test]
fn a_search_minds_no_accents_capitals_or_order() {
    for (search, is_found) in
        [("DECISION", true), ("  ", true), ("proceso decision", true), ("decisiones", false)]
    {
        assert_eq!(YuragiSearch::finds("Decisión Procesos", search), is_found, "{search}");
    }
}

#[test]
fn the_search_and_the_groups_filter_the_cards() {
    let mut harness = Scene::default().open_library();
    assert_eq!(cards(&harness), 6);
    press(&mut harness, "Procesos");
    assert_eq!(cards(&harness), 2);
    press(&mut harness, texts().library_all);
    field(&harness, texts().library_search).focus();
    harness.run();
    field(&harness, texts().library_search).type_text("decision");
    harness.run();
    assert_eq!(cards(&harness), 1);
    field(&harness, texts().library_search).type_text(" zzz");
    harness.run();
    assert!(harness.query_by_label(&texts().library_no_match("decision zzz")).is_some());
}

#[test]
fn a_widget_works_on_the_table_and_does_not_change() {
    let mut harness = Scene::default().open_detail();
    let before = harness.state().library().widgets()[0].clone();
    // The switch that lights the lamp.
    harness.get_by_label("Switch: Light").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    let page = harness.state().library_page();
    let player = page.opened().unwrap().preview.player().unwrap();
    assert!(player.diagram().shapes()[1].is_on());
    press(&mut harness, texts().common_close);
    assert!(harness.state().library_page().opened().is_none());
    assert_eq!(harness.state().library().widgets()[0], before);
}

#[test]
fn a_new_name_and_group_are_kept_when_it_closes() {
    let (mut harness, stored) =
        Scene::default().open_library_with(FakeFiles::default(), sample_library());
    open_card(&mut harness, "Atardecer");
    field(&harness, texts().library_name).focus();
    harness.run();
    harness.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    field(&harness, texts().library_name).type_text("Mar");
    harness.run();
    // The page behind has one too, so the last one.
    harness.get_all_by_label("Procesos").last().unwrap().focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    harness.key_press(Key::Escape);
    harness.run();
    let widget = stored.stored.borrow().widgets[4].clone();
    assert_eq!((widget.name.as_str(), widget.group.as_str()), ("Mar", "Procesos"));
}

#[test]
fn a_widget_that_is_used_goes_to_the_diagram() {
    let mut harness = Scene::default().open_detail();
    press(&mut harness, texts().library_use);
    assert_eq!(harness.state().screen(), AppScreen::Editor);
    let editor = harness.state().editor();
    assert_eq!(editor.diagram().shapes().len(), 5);
    let view = editor.camera.view();
    let bounds = editor.camera.rect_to_screen(editor.diagram().bounds().unwrap());
    assert!(view.contains_rect(bounds), "it is seen: {bounds:?} in {view:?}");
}

#[test]
fn one_that_is_removed_can_come_back() {
    let mut harness = Scene::default().open_detail();
    press(&mut harness, texts().library_remove);
    assert_eq!(harness.state().library().widgets().len(), 5);
    press(&mut harness, texts().editor_undo);
    assert_eq!(harness.state().library().widgets(), sample_library().widgets);
}

#[test]
fn the_library_goes_back_to_where_it_was_opened() {
    let mut harness = Scene::default().open_library();
    press(&mut harness, texts().common_back);
    assert_eq!(harness.state().screen(), AppScreen::Welcome);
    press(&mut harness, texts().welcome_start);
    harness.key_press_modifiers(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, Key::L);
    harness.run();
    assert_eq!(harness.state().screen(), AppScreen::Library);
    press(&mut harness, texts().common_back);
    assert_eq!(harness.state().screen(), AppScreen::Editor);
}

#[test]
fn what_is_in_view_is_shared_and_somebody_else_brings_it() {
    let files = FakeFiles::default();
    files.will_choose_file("a.yuragilib");
    let (mut harness, mine) = Scene::default().open_library_with(files.clone(), sample_library());
    press(&mut harness, "Circuitos");
    press(&mut harness, &texts().library_share("2"));
    harness.run();
    assert_eq!(files.proposed.borrow().as_slice(), [texts().library_share_name]);
    assert_eq!(harness.state().library().notice(), Some(&LibraryNotice::Shared(2)));

    let theirs = FakeWidgets { shared: mine.shared, ..FakeWidgets::default() };
    let mut library = LibraryState::load(Box::new(theirs));
    library.bring("a.yuragilib".as_ref());
    assert_eq!(library.widgets(), &sample_library().widgets[..2]);
    library.bring("a.yuragilib".as_ref());
    assert_eq!(library.notice(), Some(&LibraryNotice::Brought(0)), "it has them already");
    library.bring("b.yuragilib".as_ref());
    assert!(matches!(library.notice(), Some(LibraryNotice::Failed(_))));
    assert_eq!(library.widgets().len(), 2);
}

#[test]
fn a_shared_file_that_is_opened_shows_the_library() {
    let (mut harness, widgets) =
        Scene::default().open_library_with(FakeFiles::default(), Library::default());
    widgets.shared.borrow_mut().insert("a.yuragilib".into(), sample_library());
    press(&mut harness, texts().common_back);
    let ctx = harness.ctx.clone();
    harness.state_mut().open_file(&ctx, "a.yuragilib".into());
    harness.run();
    assert_eq!(harness.state().screen(), AppScreen::Library);
    assert_eq!(cards(&harness), 6);
}
