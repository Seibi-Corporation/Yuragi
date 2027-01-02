//! Figures that open pages, and a note that is only for who draws.

use egui::pos2;
use yuragi::features::editor::{EditorState, ObjectId, ShapeKind};

use super::{AppHarness, Scene};

pub const ADDRESS: &str = "https://yuragi.example/guia?a=1&b=2";

/// The figure with the address, one without it, and the note.
pub fn draw_links(state: &mut EditorState) -> [ObjectId; 3] {
    let mut add = |x: f32, words: &str| {
        let id = state.add_shape(ShapeKind::Rounded, pos2(x, 0.0));
        state.start_text(id, Some(words.to_owned()));
        state.finish_text(0.0);
        id
    };
    let [web, plain] = [add(0.0, "Abre la guía"), add(320.0, "Solo es una caja")];
    state.set_web(web, ADDRESS);
    state.select([web, plain]);
    state.connect_selection();
    let note = state.add_note();
    state.finish_text(0.0);
    state.start_text(note, Some("Preguntar a Ana".to_owned()));
    state.finish_text(0.0);
    let frame = state.diagram().shape(plain).unwrap().frame;
    state.set_frame(note, frame.translate(egui::vec2(0.0, 160.0)));
    state.select([]);
    [web, plain, note]
}

impl Scene {
    /// With the small map, and the figure that opens a page selected.
    pub fn open_links(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let [web, ..] = draw_links(editor);
        editor.shows_map = true;
        editor.fit_all();
        editor.select([web]);
        harness.run();
        harness
    }

    pub fn open_note(self) -> AppHarness {
        let mut harness = self.open_links();
        let editor = harness.state_mut().editor_mut();
        let note = editor.diagram().shapes().iter().find(|one| one.is_private).unwrap().id;
        editor.select([note]);
        harness.run();
        harness
    }
}
