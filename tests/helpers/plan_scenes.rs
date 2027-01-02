//! The plan of an app, with its tasks.

use egui::pos2;
use yuragi::features::editor::{EditorState, ObjectId, Plan, ShapeKind, Task};

use super::{AppHarness, Scene};

pub fn tasks() -> Plan {
    let task = |name: &str, days, after, done| Task { name: name.to_owned(), days, after, done };
    Plan {
        tasks: vec![
            task("Talk with who uses it", 4, None, 100),
            task("Draw the screens", 5, Some(0), 60),
            task("Choose the colors", 2, Some(0), 100),
            task("Write the code", 9, Some(1), 0),
            task("Test it", 4, Some(3), 0),
            task("Deliver it", 0, Some(4), 0),
        ],
        is_marked: true,
        repeats: false,
    }
}

pub fn draw_plan(state: &mut EditorState) -> ObjectId {
    let id = state.add_filled(ShapeKind::Plan, "a".to_owned(), pos2(0.0, 0.0));
    state.set_plan(id, tasks());
    id
}

impl Scene {
    pub fn open_plan(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_plan(editor);
        // Once the panel of what is selected is there.
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }

    pub fn open_plan_alone(self) -> AppHarness {
        let mut harness = self.open_plan();
        harness.state_mut().editor_mut().select([]);
        harness.run();
        harness
    }
}
