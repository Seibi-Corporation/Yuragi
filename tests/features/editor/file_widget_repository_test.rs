use std::fs;

use yuragi::core::errors::Failure;
use yuragi::features::editor::{EditorState, FileWidgetRepository, Widget, WidgetRepository};

use crate::helpers::sample_diagram::draw_sample;

#[test]
fn widgets_go_to_their_file_and_back() {
    let folder = tempfile::tempdir().unwrap();
    let repository = FileWidgetRepository::new(Some(folder.path().join("widgets.json")));
    assert_eq!(repository.load(), Ok(vec![]), "the first time");
    let mut state = EditorState::default();
    draw_sample(&mut state);
    let widget = Widget { name: "Circuito de lámpara".into(), content: state.diagram().clone() };
    let widgets = vec![widget.clone(), widget];
    assert_eq!(repository.save(&widgets), Ok(()));
    assert_eq!(repository.load(), Ok(widgets));
}

#[test]
fn a_damaged_file_is_a_failure() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("widgets.json");
    fs::write(&path, r#"{"widgets":[{"name":"A"}]}"#).unwrap();
    assert_eq!(FileWidgetRepository::new(Some(path)).load(), Err(Failure::Unreadable));
    assert_eq!(FileWidgetRepository::new(None).load(), Err(Failure::Storage));
}
