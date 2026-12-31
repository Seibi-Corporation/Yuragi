use egui_kittest::kittest::Queryable as _;
use yuragi::features::editor::Lesson;

use super::{AppHarness, Scene};

impl Scene {
    /// The page of the lessons.
    pub fn open_learn(self) -> AppHarness {
        let texts = self.language.texts();
        let mut harness = self.open();
        harness.get_by_label(texts.learn_title).click();
        // The arrow of the mouse would cover what comes under it.
        harness.event(egui::Event::PointerGone);
        harness.run();
        harness
    }

    /// The first step of a lesson, with its guide.
    pub fn open_guide(self) -> AppHarness {
        let mut harness = self.open_editor();
        harness.state_mut().editor_mut().learn(Lesson::First, 0);
        harness.run_steps(30);
        harness
    }
}
