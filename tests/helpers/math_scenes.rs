//! Where a formula is written.

use yuragi::features::editor::EditorState;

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
