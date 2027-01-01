//! Where the cards of technologies are.

use egui::pos2;
use yuragi::features::editor::{PanelGroup, TECHS, Tech, TechKind};

use super::app_harness::{AppHarness, Scene};

impl Scene {
    /// One of each kind, and the panel with what was looked for.
    pub fn open_techs(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        for (index, kind) in TechKind::ALL.into_iter().enumerate() {
            let (name, ..) = TECHS.iter().find(|(_, one, _)| *one == kind).unwrap();
            let place = pos2((index % 4) as f32 * 168.0, (index / 4) as f32 * 168.0);
            editor.add_tech(Tech::new(name, kind), place);
        }
        let id = editor.diagram().shapes()[5].id;
        editor.select([id]);
        editor.stage.clear();
        editor.panel = PanelGroup::Techs;
        editor.tech_search = "git".into();
        editor.fit_all();
        harness.run();
        harness
    }
}
