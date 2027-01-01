//! The last diagrams, and the ones to start from, in the first screen.

use std::path::{Path, PathBuf};

use egui::{Context, Key, pos2};
use egui_kittest::kittest::Queryable as _;
use yuragi::app::AppScreen;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Diagram, DiagramRepository as _, DocumentAction, DocumentState, EditorState,
    FileDiagramRepository, ShapeKind,
};

use crate::helpers::Scene;
use crate::helpers::fake_files::FakeFiles;

fn drawn() -> Diagram {
    let mut state = EditorState::default();
    state.add_shape(ShapeKind::Diamond, pos2(0.0, 0.0));
    state.diagram().clone()
}

fn files(names: &[&str]) -> FakeFiles {
    let files = FakeFiles::default();
    for name in names {
        files.files.borrow_mut().insert(PathBuf::from(name), drawn());
    }
    files
}

fn paths(files: &FakeFiles) -> Vec<String> {
    files.recents.borrow().iter().map(|path| path.display().to_string()).collect()
}

#[test]
fn the_last_one_goes_first_and_once() {
    let files = files(&["a", "b", "c", "d", "e", "f", "g"]);
    let (ctx, mut state) = (Context::default(), EditorState::default());
    let mut document = DocumentState::new(Box::new(files.clone()), Box::new(files.clone()));
    for name in ["a", "b", "c", "d", "e", "f", "g", "c"] {
        document.request(&ctx, &mut state, DocumentAction::OpenFile(name.into()));
    }
    assert_eq!(paths(&files), ["c", "g", "f", "e", "d", "b"]);
    document.forget_recents();
    assert!(paths(&files).is_empty());
    assert_eq!(files.files.borrow().len(), 7, "the files stay");
}

#[test]
fn one_that_is_not_there_waits_without_being_seen() {
    let files = files(&["here"]);
    *files.recents.borrow_mut() = vec!["gone".into(), "here".into()];
    let mut document = DocumentState::new(Box::new(files.clone()), Box::new(files.clone()));
    while document.look_at_recents() {}
    let names: Vec<_> = document.recents().map(yuragi::features::editor::Recent::name).collect();
    assert_eq!(names, ["here"]);
    assert_eq!(paths(&files).len(), 2, "its disk can come back");
}

#[test]
fn the_list_is_kept_in_a_file() {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("recents.json");
    let files = || FileDiagramRepository::new(None).with_recents(Some(path.clone()));
    assert!(files().recents().is_empty());
    files().keep_recents(&["one.yuragi".into()]);
    assert_eq!(files().recents(), [Path::new("one.yuragi")]);
    std::fs::write(&path, "nonsense").expect("written");
    assert!(files().recents().is_empty());
}

#[test]
fn the_keyboard_opens_the_last_one() {
    let files = files(&["work/plan.yuragi"]);
    *files.recents.borrow_mut() = vec!["work/plan.yuragi".into()];
    let mut harness = Scene::default().open_files(files);
    let texts = AppLanguage::English.texts();
    harness.get_by_label(&texts.library_open_named("plan", "work")).focus();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().screen(), AppScreen::Editor);
    assert_eq!(harness.state().document().name().as_deref(), Some("plan"));
    assert_eq!(harness.state().editor().diagram().shapes().len(), 1);
}

#[test]
fn one_that_is_made_starts_without_a_file() {
    for language in AppLanguage::ALL {
        let texts = language.texts();
        let names = [
            (texts.welcome_start_flow, texts.chips_panel_shapes),
            (texts.welcome_start_data, texts.uml_panel),
            (texts.welcome_start_talk, texts.uml_panel),
            (texts.tales_kind_http, texts.stories_panel),
            (texts.stories_kind_bubble, texts.stories_panel),
            (texts.welcome_start_circuit, texts.circuits_panel),
        ];
        for (name, about) in names {
            let mut harness = Scene { language, ..Scene::default() }.open();
            let label = texts.library_open_named(name, about);
            harness.get_by_label(&label).scroll_to_me();
            harness.run();
            harness.get_by_label(&label).click();
            harness.run();
            assert_eq!(harness.state().screen(), AppScreen::Editor, "{name}");
            let editor = harness.state().editor();
            assert!(editor.diagram().shapes().len() > 1, "{name}");
            let bounds = editor.diagram().bounds().expect("something");
            let view = editor.camera.view();
            assert!(view.contains_rect(editor.camera.rect_to_screen(bounds)), "{name} is not seen");
            assert!(harness.state().document().is_saved(editor), "nothing to lose yet");
            assert_eq!(harness.state().document().name(), None);
        }
    }
}
