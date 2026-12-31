use egui::{pos2, vec2};
use yuragi::core::l10n::AppLanguage;
use yuragi::core::motion::YuragiCurve;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Animation, BlockKind, EditorState, Effect, Event, Example, Noise, ObjectId, Piece, ReadyNoise,
    Recipe, ShapeKind, Skin, Slot, Sound, Texture, TrickKind,
};

use super::{AppHarness, Scene};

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

impl Scene {
    /// Every texture with its name, and the lever of the examples.
    pub fn open_textures(self) -> AppHarness {
        let texts = self.language.texts();
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let kinds = [ShapeKind::Rounded, ShapeKind::Ellipse, ShapeKind::Rectangle];
        for (index, skin) in Skin::ALL.into_iter().enumerate() {
            let place = vec2((index % 6) as f32 * 190.0, (index / 6) as f32 * 130.0);
            let id = editor.add_shape(kinds[index % kinds.len()], place.to_pos2());
            editor.start_text(id, Some(skin.name(texts).to_owned()));
            editor.finish_text(0.0);
            if skin.is_tinted() {
                editor.set_swatch(YuragiSwatch::Blue);
            }
            editor.set_texture(Some(Texture::new(skin)));
        }
        editor
            .add_widget(&Example::Lever.content(AppLanguage::Spanish.texts()), pos2(1040.0, 420.0));
        let first = editor.diagram().shapes()[0].id;
        editor.select([first]);
        editor.fit_all();
        harness.run();
        harness
    }
}
