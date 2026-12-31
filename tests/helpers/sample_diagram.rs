use egui::{Rect, pos2, vec2};
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{EditorState, ObjectId, ShapeKind};

/// Draws a small process: every figure with a text, three colors and three
/// connectors. Returns the first two shapes.
pub fn draw_sample(state: &mut EditorState) -> [ObjectId; 2] {
    let mut add = |kind, x: f32, y: f32, text: &str, swatch| {
        let id = state.add_shape(kind, pos2(x, y));
        state.set_frame(id, Rect::from_center_size(pos2(x, y), vec2(144.0, 72.0)));
        state.set_swatch(swatch);
        state.start_text(id, Some(text.to_owned()));
        state.finish_text(0.0);
        id
    };
    let start = add(ShapeKind::Rounded, 120.0, 88.0, "Switch", YuragiSwatch::Vermilion);
    let ask = add(ShapeKind::Diamond, 360.0, 88.0, "Is it on?", YuragiSwatch::Paper);
    let lamp = add(ShapeKind::Ellipse, 360.0, 256.0, "Lamp", YuragiSwatch::Amber);
    let log = add(ShapeKind::Cylinder, 120.0, 256.0, "Log", YuragiSwatch::Blue);
    for pair in [[start, ask], [ask, lamp], [lamp, log]] {
        state.select(pair);
        state.connect_selection();
    }
    state.select([]);
    [start, ask]
}
