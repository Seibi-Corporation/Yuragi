//! How a file was each time it was saved.

use std::time::{Duration, SystemTime};

use egui::pos2;
use egui_kittest::kittest::Queryable as _;
use yuragi::core::l10n::AppLanguage;
use yuragi::features::editor::{
    Ago, DiagramRepository as _, EditorState, FileDiagramRepository, FileVersions, ShapeKind,
};

use crate::helpers::Scene;

#[test]
fn each_time_it_is_saved_one_is_kept() {
    let folder = tempfile::tempdir().unwrap();
    let files =
        FileDiagramRepository::new(None).with_versions(Some(folder.path().join("versions")));
    let path = folder.path().join("plan.yuragi");
    let mut state = EditorState::default();
    for count in 1..=3 {
        state.add_shape(ShapeKind::Ellipse, pos2(0.0, 0.0));
        files.save(&path, state.diagram()).unwrap();
        // Saved again without changes, there is nothing to tell.
        files.save(&path, state.diagram()).unwrap();
        assert_eq!(files.versions(&path).len(), count);
        std::thread::sleep(Duration::from_millis(5));
    }
    let versions = files.versions(&path);
    let counts = versions.iter().map(|when| files.version(&path, *when).unwrap().shapes().len());
    assert_eq!(counts.collect::<Vec<_>>(), [3, 2, 1], "the last one goes first");
    assert!(files.versions(&folder.path().join("other.yuragi")).is_empty());
}

#[test]
fn a_file_of_before_is_kept_the_first_time() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("plan.yuragi");
    let mut state = EditorState::default();
    FileDiagramRepository::new(None).save(&path, state.diagram()).unwrap();
    let files =
        FileDiagramRepository::new(None).with_versions(Some(folder.path().join("versions")));
    state.add_shape(ShapeKind::Ellipse, pos2(0.0, 0.0));
    files.save(&path, state.diagram()).unwrap();
    assert_eq!(files.versions(&path).len(), 2);
}

#[test]
fn they_never_fill_the_disk() {
    let folder = tempfile::tempdir().unwrap();
    let versions = FileVersions::new(folder.path().join("versions"));
    let path = folder.path().join("plan.yuragi");
    let first = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    for index in 0..90_u32 {
        std::fs::write(&path, index.to_string()).unwrap();
        versions.keep(&path, first + Duration::from_secs(u64::from(index) * 60)).unwrap();
    }
    let all = versions.of(&path);
    assert_eq!(all.len(), 60);
    assert_eq!(all.last(), Some(&first), "the first one tells how it began");
    // The last twenty are one after another.
    for pair in all[..20].windows(2) {
        assert_eq!(pair[0].duration_since(pair[1]).unwrap().as_secs(), 60);
    }
}

#[test]
fn how_long_ago_it_was() {
    let now = SystemTime::now();
    for (seconds, ago) in [
        (5, Ago::Now),
        (61, Ago::Minutes(1)),
        (3599, Ago::Minutes(59)),
        (7200, Ago::Hours(2)),
        (200_000, Ago::Days(2)),
    ] {
        assert_eq!(Ago::of(now - Duration::from_secs(seconds), now), ago);
    }
    assert_eq!(Ago::of(now + Duration::from_secs(99), now), Ago::Now);
}

#[test]
fn going_back_can_be_undone() {
    let mut harness = Scene::default().open_versions();
    let texts = AppLanguage::English.texts();
    let now = harness.state().editor().diagram().clone();
    harness.get_by_label(&texts.versions_days("2")).click();
    harness.run();
    assert_eq!(harness.state().editor().diagram(), &now, "looking changes nothing");
    harness.get_by_label(texts.versions_back).click();
    harness.run();
    assert!(harness.state().document().versions().is_none());
    assert!(harness.state().editor().diagram().shapes().len() < now.shapes().len());
    harness.state_mut().editor_mut().undo();
    assert!(harness.state().editor().diagram().is_same_document(&now));
}
