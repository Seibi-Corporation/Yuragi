//! A mind map with two levels.

use egui::{Event, Vec2, vec2};
use yuragi::features::editor::{EditorState, ObjectId};

use super::{AppHarness, Scene};

const BRANCHES: [(&str, &[&str]); 4] = [
    ("Comida", &["Tacos", "Mariscos"]),
    ("Transporte", &["Avión", "Camión", "A pie"]),
    ("Hospedaje", &["Hotel"]),
    ("Paseos", &[]),
];

fn write(state: &mut EditorState, words: &str) {
    words.clone_into(&mut state.draft_mut().unwrap().text);
    let long = 24.0 + 8.0 * words.chars().count() as f32;
    state.finish_idea(vec2(long, 36.0).max(Vec2::splat(36.0)));
}

/// Gives the first idea.
pub fn draw_map(state: &mut EditorState) -> ObjectId {
    let first = state.add_map("Vacaciones");
    for (name, below) in BRANCHES {
        let branch = state.add_branch(first, None).unwrap();
        write(state, name);
        for words in below {
            state.add_branch(branch, None).unwrap();
            write(state, words);
        }
    }
    state.select([]);
    first
}

pub fn type_words(harness: &mut AppHarness, words: &str) {
    harness.event(Event::Text(words.to_owned()));
    harness.run();
}

impl Scene {
    /// A mind map with a branch that is selected.
    pub fn open_ideas(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_map(editor);
        editor.fit_all();
        harness.run();
        harness
    }

    pub fn open_idea(self) -> AppHarness {
        let mut harness = self.open_ideas();
        let editor = harness.state_mut().editor_mut();
        let id = editor.diagram().shapes()[1].id;
        editor.select([id]);
        harness.run();
        harness
    }
}
