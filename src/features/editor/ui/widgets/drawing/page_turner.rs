use egui::{Ui, vec2};

use super::super::super::state::{Camera, EditorState};
use super::canvas_overlay::{pattern, picture_with_words};
use crate::core::theme::{YuragiColors, YuragiTheme};

/// The page that goes out while the diagram is used.
pub struct PageTurner;

impl PageTurner {
    /// Paints it where it is now. Gives the camera for the one that comes.
    pub fn show(ui: &Ui, state: &EditorState) -> Camera {
        let Some(turn) = state.page_turn() else { return state.camera };
        let width = state.camera.view().width();
        let [was, now] = turn.places().map(|place| vec2(place * width, 0.0));
        let (camera, ctx) = (turn.camera.moved(was), ui.ctx().clone());
        turn.was.background.color.scope(&ctx, || {
            let (colors, painter) = (YuragiColors::of(&ctx), ui.painter());
            painter.rect_filled(camera.view(), 0.0, colors.background);
            pattern(painter, &camera, turn.was.background.pattern, colors.grid);
            if let Some(bounds) = turn.was.bounds() {
                let painter = painter.with_clip_rect(ui.clip_rect().intersect(camera.view()));
                let place = camera.rect_to_screen(bounds);
                picture_with_words(&painter, &turn.was, place, YuragiTheme::current(&ctx));
            }
        });
        state.camera.moved(now)
    }
}
