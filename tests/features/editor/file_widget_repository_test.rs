use std::fs;

use yuragi::core::errors::Failure;
use yuragi::core::motion::YuragiCurve;
use yuragi::features::editor::{
    EditorState, FileWidgetRepository, Library, SavedCurve, Widget, WidgetRepository,
};

use crate::helpers::sample_diagram::draw_sample;

#[test]
fn widgets_go_to_their_file_and_back() {
    let folder = tempfile::tempdir().unwrap();
    let repository = FileWidgetRepository::new(Some(folder.path().join("widgets.json")));
    assert_eq!(repository.load(), Ok(Library::default()), "the first time");
    let mut state = EditorState::default();
    draw_sample(&mut state);
    let widget = Widget {
        name: "Circuito de lámpara".into(),
        group: "Luz".into(),
        content: state.diagram().clone(),
    };
    let curve = SavedCurve { name: "Resorte".into(), curve: YuragiCurve::OVERSHOOT };
    let library = Library {
        widgets: vec![widget.clone(), widget],
        curves: vec![curve],
        ..Library::default()
    };
    assert_eq!(repository.save(&library), Ok(()));
    assert_eq!(repository.load(), Ok(library));
}

#[test]
fn a_damaged_file_is_a_failure() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("widgets.json");
    fs::write(&path, r#"{"widgets":[{"name":"A"}]}"#).unwrap();
    assert_eq!(FileWidgetRepository::new(Some(path)).load(), Err(Failure::Unreadable));
    assert_eq!(FileWidgetRepository::new(None).load(), Err(Failure::Storage));
}

#[test]
fn a_file_from_before_the_curves_still_opens() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("widgets.json");
    fs::write(&path, r#"{"widgets":[]}"#).unwrap();
    assert_eq!(FileWidgetRepository::new(Some(path)).load(), Ok(Library::default()));
}
