//! How long the app takes with large diagrams, for the README:
//! `cargo test --release --test yuragi_tests speed_of_the_readme -- --ignored --nocapture`.

use std::time::{Duration, Instant};

use egui::{pos2, vec2};
use yuragi::core::l10n::AppLanguage;
use yuragi::core::theme::YuragiTheme;
use yuragi::features::editor::{
    Diagram, DiagramRepository as _, EditorState, ExportKind, ExportLooks, ExportOrder,
    FileDiagramRepository, ShapeKind, StillCamera,
};

use crate::helpers::Scene;

const TIMES: usize = 7;

/// Figures in rows, each one joined to the one before it.
fn large(count: u16) -> Diagram {
    let mut state = EditorState::default();
    let mut before = None;
    for index in 0..count {
        let (column, row) = (f32::from(index % 40), f32::from(index / 40));
        let id = state.add_shape(ShapeKind::Rounded, pos2(column * 200.0, row * 120.0));
        state.start_text(id, Some(format!("Step {index}")));
        state.finish_text(0.0);
        if let Some(before) = before.replace(id) {
            state.select([before, id]);
            state.connect_selection();
        }
    }
    state.diagram().clone()
}

/// The one in the middle of some tries, in milliseconds.
fn usual(mut work: impl FnMut()) -> f64 {
    let mut times: Vec<Duration> = (0..TIMES)
        .map(|_| {
            let start = Instant::now();
            work();
            start.elapsed()
        })
        .collect();
    times.sort();
    times[TIMES / 2].as_secs_f64() * 1000.0
}

#[test]
#[ignore = "it only measures, for the table of the README"]
fn speed_of_the_readme() {
    let folder = tempfile::tempdir().unwrap();
    let repository = FileDiagramRepository::new(None);
    println!("| Figures | Open the file | Save it | One frame, all in view | Export to SVG |");
    for count in [100, 1_000, 5_000] {
        let diagram = large(count);
        let path = folder.path().join("large.yuragi");
        let save = usual(|| repository.save(&path, &diagram).unwrap());
        let open = usual(|| _ = repository.open(&path).unwrap());
        let mut harness = Scene { size: vec2(1280.0, 800.0), ..Scene::default() }.open_editor();
        let editor = harness.state_mut().editor_mut();
        editor.replace(diagram.clone());
        editor.fit_all();
        harness.run_steps(5);
        let frame = usual(|| harness.step());
        let export = usual(|| {
            let texts = AppLanguage::English.texts();
            let looks = ExportLooks { theme: YuragiTheme::Light, texts, pack: None, logos: None };
            let pages = vec![("Large".to_owned(), diagram.clone())];
            let order = ExportOrder { kind: ExportKind::Svg, pages, ..ExportOrder::default() };
            let path = folder.path().join("large.svg");
            StillCamera::write(&order, &looks, &path, &|_| {}).unwrap();
        });
        println!("| {count} | {open:.1} ms | {save:.1} ms | {frame:.1} ms | {export:.1} ms |");
    }
}
