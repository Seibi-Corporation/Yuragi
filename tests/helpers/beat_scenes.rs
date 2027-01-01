//! A presentation with its moments.

use egui::{Rect, vec2};
use yuragi::features::editor::{EditorState, FilmPiece};

use super::sample_film::draw_film;
use super::{AppHarness, Scene};

/// Two moments: one that looks at the first figure, and one at the last.
pub fn draw_beats(state: &mut EditorState) -> [u32; 2] {
    let [first, _, last] = draw_film(state);
    state.select([]);
    state.reel.is_open = true;
    let add = |state: &mut EditorState, id, time: f32, words: &str, note: &str| {
        let frame = state.diagram().shape(id).unwrap().frame.expand2(vec2(80.0, 60.0));
        state.go_to(time);
        state.add_beat();
        state.change_beat(|beat| {
            beat.look_at(Some(frame));
            words.clone_into(&mut beat.words);
            note.clone_into(&mut beat.note);
        });
        state.selected_beat().unwrap().id
    };
    [
        add(state, first, 0.5, "Todo empieza con una idea.", "Contar la historia de la cafetería."),
        add(state, last, 2.5, "Y termina cuando está listo.", "Hacer una pausa aquí."),
    ]
}

impl Scene {
    /// The timeline with the moments, and one selected.
    pub fn open_beats(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let [first, _] = draw_beats(editor);
        editor.select_piece(Some(FilmPiece::Beat(first)));
        editor.fit_all();
        harness.run();
        harness
    }

    /// The first moment while it is presented, with a line over it.
    pub fn open_beat_show(self) -> AppHarness {
        let mut harness = self.open_beats();
        let editor = harness.state_mut().editor_mut();
        editor.start_show(false);
        editor.reel.time = 2.0;
        editor.reel.is_playing = false;
        harness.run_steps(6);
        let editor = harness.state_mut().editor_mut();
        let place = Rect::from_center_size(editor.camera.center(), vec2(200.0, 110.0));
        let corners =
            [place.left_top(), place.right_top(), place.right_bottom(), place.left_bottom()];
        for corner in corners.into_iter().chain([place.left_top() + vec2(0.0, 4.0)]) {
            editor.ink.draw(corner, 0.0);
        }
        editor.ink.lift();
        harness.run_steps(3);
        harness
    }
}
