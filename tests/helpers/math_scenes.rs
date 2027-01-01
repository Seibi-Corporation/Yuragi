//! Where a formula is written.

use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use egui::{Key, Modifiers};
use yuragi::features::editor::EditorState;

use super::fake_files::FakeFiles;
use super::sample_diagram::draw_sample;
use super::{AppHarness, Scene};

pub const SQUARES: &str = r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}";

/// Adds a formula, and says which one it is.
pub fn add_formula(state: &mut EditorState, text: &str) -> yuragi::features::editor::ObjectId {
    state.select([]);
    state.open_math();
    let open = state.math_mut().unwrap();
    text.clone_into(&mut open.text);
    open.go_on();
    assert_eq!(open.problem(), None, "{text}");
    state.use_math();
    state.selection().single().unwrap()
}

impl Scene {
    /// Three versions of a file, and the window where they are.
    pub fn open_versions(self) -> AppHarness {
        let files = FakeFiles::default();
        let mut state = EditorState::default();
        let path = PathBuf::from("plan.yuragi");
        for hours in [50, 3, 0_u64] {
            draw_sample(&mut state);
            let when = SystemTime::now() - Duration::from_secs(hours * 3600 + 120);
            files.versions.borrow_mut().push((path.clone(), when, state.diagram().clone()));
        }
        files.files.borrow_mut().insert(path.clone(), state.diagram().clone());
        let mut harness = self.open_files(files);
        let ctx = harness.ctx.clone();
        harness.state_mut().open_file(&ctx, path);
        harness.run();
        harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::H);
        harness.run();
        assert!(harness.state().document().versions().is_some());
        harness
    }

    pub fn open_math(self) -> AppHarness {
        self.open_math_with(SQUARES)
    }

    /// A command that does not exist.
    pub fn open_wrong_math(self) -> AppHarness {
        let mut harness = self.open_math();
        harness.state_mut().editor_mut().math_mut().unwrap().text.push_str(r" + \frak");
        harness.run();
        harness.state_mut().editor_mut().math_mut().unwrap().text.push_str(r"tal{1}{2}");
        harness.run();
        harness
    }

    fn open_math_with(self, text: &str) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        editor.select([]);
        editor.open_math();
        text.clone_into(&mut editor.math_mut().unwrap().text);
        harness.run();
        harness
    }
}
