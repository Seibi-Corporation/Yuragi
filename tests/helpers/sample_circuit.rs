use egui::pos2;
use yuragi::core::motion::YuragiCurve;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    BlockKind, Check, Condition, EditorState, Effect, ObjectId, ShapeKind, Slot,
};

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
    state.add_action(button);
    state.select([]);
    button
}

/// Adds to the event of the button some pieces inside others.
pub fn draw_script(state: &mut EditorState) {
    let script = state.diagram().scripts()[0].id;
    let source = state.diagram().scripts()[0].source;
    let lamp = state.diagram().shapes()[1].id;
    let mut add =
        |within, index, kind| state.add_block(Slot { script, within, index }, kind).unwrap();
    let holder = add(None, 1, BlockKind::Repeat { times: 3, blocks: vec![] });
    let within = Some((holder, false));
    let curve = YuragiCurve::EASE_IN_OUT;
    add(within, 0, BlockKind::Move { target: source, by: [72.0, 0.0], seconds: 0.8, curve });
    add(within, 1, BlockKind::Wait { seconds: 0.5 });
    let condition = Condition { object: lamp, check: Check::IsOn };
    let choice = BlockKind::If { condition, blocks: vec![], otherwise: Some(vec![]) };
    let choice = add(None, 2, choice);
    let paint = Effect::Paint(YuragiSwatch::Green);
    add(Some((choice, false)), 0, BlockKind::Do { target: source, effect: paint });
}
