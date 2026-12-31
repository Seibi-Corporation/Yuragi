use std::fs;

use yuragi::core::errors::Failure;
use yuragi::features::editor::{
    Diagram, DiagramRepository, EditorState, FileDiagramRepository, WorkDraft,
};

use crate::helpers::sample_diagram::draw_sample;

fn sample() -> Diagram {
    let mut state = EditorState::default();
    draw_sample(&mut state);
    state.diagram().clone()
}

#[test]
fn a_diagram_goes_to_its_file_and_back() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("Lámpara y switch.yuragi");
    let repository = FileDiagramRepository::new(None);
    assert_eq!(repository.save(&path, &sample()), Ok(()));
    assert_eq!(repository.open(&path), Ok(sample()));
}

#[test]
fn a_missing_or_broken_file_is_a_failure() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.yuragi");
    let repository = FileDiagramRepository::new(None);
    assert_eq!(repository.open(&path), Err(Failure::Storage));
    fs::write(&path, "half a fi").unwrap();
    assert_eq!(repository.open(&path), Err(Failure::Unreadable));
}

#[test]
fn a_draft_is_kept_until_it_is_forgotten() {
    let folder = tempfile::tempdir().unwrap();
    let repository = FileDiagramRepository::new(Some(folder.path().join("draft.json")));
    assert_eq!(repository.draft(), None);
    let draft = WorkDraft { diagram: sample(), path: None };
    assert_eq!(repository.keep_draft(&draft), Ok(()));
    assert_eq!(repository.draft(), Some(draft));
    repository.forget_draft();
    repository.forget_draft();
    assert_eq!(repository.draft(), None);
}
