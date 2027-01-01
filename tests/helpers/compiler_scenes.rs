//! Where the compiler is.

use yuragi::features::editor::CompileStep;

use super::{AppHarness, Scene};

impl Scene {
    /// The compiler, with the program that it begins with and its tree.
    pub fn open_compiler(self) -> AppHarness {
        let mut harness = self.open_editor();
        let example = self.language.texts().compiler_example;
        harness.state_mut().editor_mut().open_compiler(None, example);
        harness.run();
        harness
    }

    pub fn open_compiler_words(self) -> AppHarness {
        self.compiler_at(CompileStep::Words, "")
    }

    pub fn open_compiler_orders(self) -> AppHarness {
        self.compiler_at(CompileStep::Orders, "")
    }

    /// The same with something that is not right.
    pub fn open_wrong_compiler(self) -> AppHarness {
        self.compiler_at(CompileStep::Tree, "\nshow total")
    }

    fn compiler_at(self, step: CompileStep, more: &str) -> AppHarness {
        let mut harness = self.open_compiler();
        let open = harness.state_mut().editor_mut().compiling_mut().unwrap();
        open.step = step;
        open.text.push_str(more);
        harness.run();
        harness
    }

    /// A processor with a program in the easy language.
    pub fn open_easy_processor(self) -> AppHarness {
        let mut harness = self.open_compiler();
        let editor = harness.state_mut().editor_mut();
        editor.use_program();
        editor.fit_all();
        harness.run();
        harness
    }
}
