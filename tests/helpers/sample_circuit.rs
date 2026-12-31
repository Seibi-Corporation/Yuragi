use egui::pos2;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{EditorState, ObjectId, ShapeKind};

/// Draws one of each part: a switch that lights a lamp, and a slider that moves
/// a meter. The button has an action of its own. Returns the button.
pub fn draw_circuit(state: &mut EditorState) -> ObjectId {
    let mut add = |kind, x: f32, y: f32, text: &str, swatch| {
        let id = state.add_shape(kind, pos2(x, y));
        state.set_swatch(swatch);
        state.start_text(id, Some(text.to_owned()));
        state.finish_text(0.0);
        id
    };
    let switch = add(ShapeKind::Switch, 88.0, 76.0, "Light", YuragiSwatch::Ink);
    let lamp = add(ShapeKind::Lamp, 256.0, 76.0, "Kitchen", YuragiSwatch::Amber);
    let slider = add(ShapeKind::Slider, 112.0, 196.0, "Speed", YuragiSwatch::Blue);
    let meter = add(ShapeKind::Meter, 112.0, 296.0, "Motor", YuragiSwatch::Green);
    let button = add(ShapeKind::Button, 272.0, 196.0, "Surprise", YuragiSwatch::Vermilion);
    for pair in [[switch, lamp], [slider, meter]] {
        state.select(pair);
        state.connect_selection();
    }
    state.add_rule(button);
    state.select([]);
    button
}
