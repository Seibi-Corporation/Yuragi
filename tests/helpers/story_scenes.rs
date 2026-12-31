//! Where the stories of computing are.

use egui::pos2;
use yuragi::features::editor::{PanelGroup, StoryKind};

use super::app_harness::{AppHarness, Scene};

impl Scene {
    /// The panel, and a search that is selected.
    pub fn open_stories(self) -> AppHarness {
        self.open_some(&[StoryKind::Binary])
    }

    pub fn open_story_in_use(self) -> AppHarness {
        let mut harness = self.open_some(&[StoryKind::Quick]);
        harness.key_press(egui::Key::F5);
        harness.run();
        harness
    }

    /// All of them, in the middle of what they tell.
    pub fn open_every_story(self) -> AppHarness {
        let all: Vec<_> = StoryKind::all().collect();
        self.open_some(&all)
    }

    fn open_some(self, kinds: &[StoryKind]) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        for (index, kind) in kinds.iter().enumerate() {
            let place = pos2((index % 6) as f32 * 432.0, (index / 6) as f32 * 356.0);
            let id = editor.add_story(*kind, place);
            editor.set_level(id, 50.0);
        }
        if kinds.len() > 1 {
            editor.select([]);
        }
        editor.stage.clear();
        editor.panel = PanelGroup::Stories;
        editor.fit_all();
        harness.run();
        harness
    }
}
