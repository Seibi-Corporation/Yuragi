use egui::pos2;
use yuragi::core::motion::YuragiCurve;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Animation, BlockKind, EditorState, Effect, Event, Noise, ObjectId, Piece, ReadyNoise, Recipe,
    ShapeKind, Slot, Sound, TrickKind,
};

/// A lever that swings, sounds and goes a little to the side when it is
/// pressed. It lets sparks out while it is dragged, and jumps when it lands.
/// With a sound of a person, that is the one of the press.
pub fn draw_lever(state: &mut EditorState, own: Option<&Sound>) -> ObjectId {
    let base = state.add_shape(ShapeKind::Rounded, pos2(0.0, 90.0));
    state.set_swatch(YuragiSwatch::Ink);
    let lever = state.add_shape(ShapeKind::Rectangle, pos2(0.0, 0.0));
    state.start_text(lever, Some("Palanca".to_owned()));
    state.finish_text(0.0);
    state.set_swatch(YuragiSwatch::Vermilion);
    let ready = |kind| Effect::Sound { noise: Noise::Ready(kind), volume: Noise::VOLUME };
    let move_like = |recipe, seconds| Effect::Animate(Animation::new(recipe, seconds));
    let pressed = [
        BlockKind::Do { target: lever, effect: ready(ReadyNoise::Clack) },
        BlockKind::Do { target: lever, effect: move_like(Recipe::Swing, 0.6) },
        BlockKind::Move {
            target: lever,
            by: [16.0, 0.0],
            seconds: 0.2,
            curve: YuragiCurve::EASE_IN_OUT,
        },
    ];
    let sparks = move_like(Recipe::Trick(TrickKind::Sparks), 0.6);
    let dragged = [
        BlockKind::Do { target: lever, effect: ready(ReadyNoise::Zap) },
        BlockKind::Do { target: lever, effect: sparks },
    ];
    let dropped = [BlockKind::Do { target: lever, effect: move_like(Recipe::Bounce, 0.6) }];
    let all: [(Event, &[BlockKind]); 3] =
        [(Event::Pressed, &pressed), (Event::Dragged, &dragged), (Event::Dropped, &dropped)];
    for (event, blocks) in all {
        let script = state.add_script(lever, event);
        for (index, kind) in blocks.iter().enumerate() {
            let slot = Slot { script, within: None, index };
            state.place(lever, Piece::New(kind.clone()), Some(slot));
        }
    }
    if let Some(sound) = own {
        let mut diagram = state.diagram().clone();
        let noise = Noise::Own(diagram.keep_noise("Mía", sound));
        let block = diagram.scripts()[0].blocks[0].id;
        let effect = Effect::Sound { noise, volume: Noise::VOLUME };
        diagram.set_block(block, BlockKind::Do { target: lever, effect });
        state.replace(diagram);
    }
    state.select([base, lever]);
    state.group_selection();
    lever
}
