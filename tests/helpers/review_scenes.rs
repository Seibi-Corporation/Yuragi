//! A diagram with one thing of each kind that could be better.

use egui::{Rect, pos2, vec2};
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{EditorState, ObjectId, ShapeKind};

use super::{AppHarness, Scene};

const LONG: &str = "Aquí hay muchas más palabras de las que caben en una figura tan bajita";

pub fn add(state: &mut EditorState, words: &str, place: Rect) -> ObjectId {
    let id = state.add_shape(ShapeKind::Rectangle, place.center());
    state.start_text(id, Some(words.to_owned()));
    state.finish_text(0.0);
    state.set_frame(id, place);
    id
}

pub fn box_at(x: f32, y: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(160.0, 80.0))
}

/// Four that are fine, joined one to another.
pub fn draw_fine(state: &mut EditorState) -> [ObjectId; 4] {
    let steps = [("Uno", 0.0), ("Dos", 240.0), ("Tres", 480.0), ("Cuatro", 720.0)];
    let ids = steps.map(|(name, x)| add(state, name, box_at(x, 0.0)));
    for pair in ids.windows(2) {
        state.select(pair.iter().copied());
        state.connect_selection();
    }
    state.select([]);
    ids
}

/// And the ones that are not: cut, over another, hidden, faint, loose and
/// empty, and lost.
pub fn draw_wrong(state: &mut EditorState) {
    let ids = draw_fine(state);
    let cut = Rect::from_min_size(pos2(0.0, 160.0), vec2(120.0, 24.0));
    let cut = add(state, LONG, cut);
    let over = add(state, "Encima", box_at(620.0, 40.0));
    let hidden = add(state, "Tapada", box_at(260.0, 200.0).shrink(20.0));
    let cover = add(state, "Tapa", box_at(260.0, 200.0));
    for id in [cut, over, hidden, cover] {
        state.select([ids[0], id]);
        state.connect_selection();
    }
    let dark = add(state, "Fondo", box_at(0.0, 320.0));
    state.select([dark]);
    state.set_swatch(YuragiSwatch::Ink);
    let faint = state.add_shape(ShapeKind::Text, box_at(0.0, 320.0).center());
    state.start_text(faint, Some("Apenas".to_owned()));
    state.finish_text(0.0);
    add(state, "", box_at(480.0, 320.0));
    state.set_web(ids[1], "javascript:alert(1)");
    state.select([]);
}

impl Scene {
    pub fn open_review(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_wrong(editor);
        editor.toggle_review();
        editor.fit_all();
        harness.run();
        harness
    }

    /// Without figures one over another, where a ring would go over the next.
    pub fn open_review_apart(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let ids = draw_fine(editor);
        add(editor, "", box_at(0.0, 200.0));
        editor.set_web(ids[1], "javascript:alert(1)");
        editor.set_frame(ids[2], Rect::from_min_size(pos2(480.0, 30.0), vec2(20.0, 20.0)));
        editor.toggle_review();
        editor.select([]);
        editor.fit_all();
        harness.run();
        harness
    }
}
