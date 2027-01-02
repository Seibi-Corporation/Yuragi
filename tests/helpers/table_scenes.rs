//! Three machines, and the table that says how they are.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use egui::pos2;
use yuragi::features::editor::{EditorState, ObjectId, ShapeKind, Source};

use super::{AppHarness, Scene};

pub const SHEET: &str = "Máquinas";

pub fn workbook() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/samples/machines.xlsx")
}

pub fn draw_machines(state: &mut EditorState) -> [ObjectId; 3] {
    let machines = [("Prensa", 0.0), ("torno", 120.0), ("Horno", 240.0)];
    let ids = machines.map(|(name, y)| {
        let id = state.add_shape(ShapeKind::Meter, pos2(0.0, y));
        state.start_text(id, Some(name.to_owned()));
        state.finish_text(0.0);
        id
    });
    state.select([]);
    ids
}

/// Waits for the thread that reads it.
pub fn follow(state: &mut EditorState, now: f64, is_done: impl Fn(&EditorState) -> bool) {
    let limit = Instant::now() + Duration::from_secs(20);
    let ctx = egui::Context::default();
    while !is_done(state) {
        assert!(Instant::now() < limit, "the table never came");
        state.follow_table(&ctx, now);
        std::thread::sleep(Duration::from_millis(5));
    }
}

impl Scene {
    pub fn open_live_table(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_machines(editor);
        editor.bring_table(&workbook());
        let path = workbook().to_string_lossy().into_owned();
        editor.set_source(Some(Source { path, sheet: SHEET.to_owned(), ..Source::default() }));
        follow(editor, 0.0, |state| state.live.table().is_some());
        editor.fit_all();
        harness.run();
        harness
    }
}
