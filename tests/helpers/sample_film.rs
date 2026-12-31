use egui::pos2;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{EditorState, FilmGrip, FilmPiece, ObjectId, Recipe, ShapeKind};

use super::{AppHarness, Scene};

/// Three ideas that come in one after another, joined by lines, and a star of
/// the show that turns at the end.
pub fn draw_film(state: &mut EditorState) -> [ObjectId; 3] {
    let things = [
        ("Idea", ShapeKind::Ellipse, YuragiSwatch::Amber, 0.0, Recipe::Pop),
        ("Plan", ShapeKind::Rounded, YuragiSwatch::Blue, 0.8, Recipe::Slide),
        ("Listo", ShapeKind::Diamond, YuragiSwatch::Green, 1.6, Recipe::Drop),
    ];
    let mut x = 0.0;
    let ids = things.map(|(name, kind, swatch, time, recipe)| {
        let id = state.add_shape(kind, pos2(x, 0.0));
        x += 320.0;
        state.set_swatch(swatch);
        state.start_text(id, Some(name.to_owned()));
        state.finish_text(0.0);
        state.select([id]);
        state.go_to(time);
        state.add_clip(recipe);
        id
    });
    for pair in ids.windows(2) {
        state.select(pair.iter().copied());
        state.connect_selection();
    }
    state.select([ids[2]]);
    state.go_to(3.0);
    state.add_clip(Recipe::Spin);
    // Everything goes out at the end.
    for id in ids {
        state.select([id]);
        state.go_to(4.2);
        state.add_clip(Recipe::Fade);
        state.change_clip(|clip| clip.goes_out = true);
    }
    state.close_step();
    state.go_to(0.0);
    state.select([]);
    state.reel.selected = None;
    ids
}

impl Scene {
    /// The timeline open with everything in its place, and a movement selected.
    pub fn open_film(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let [_, plan, _] = draw_film(editor);
        editor.toggle_film();
        editor.go_to(2.6);
        editor.select_piece(Some(FilmPiece::Clip(plan, 0)));
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }

    /// The timeline with nothing yet.
    pub fn open_empty_film(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        editor.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
        editor.toggle_film();
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }
}

/// Takes a piece with the pointer, as a drag does.
pub fn carry(state: &mut EditorState, piece: FilmPiece, grip: FilmGrip, by: f32, near: f32) {
    state.take_piece(piece, grip);
    state.carry_piece(by / 2.0, near);
    state.carry_piece(by, near);
    state.leave_piece();
}
