use egui::text::{LayoutJob, TextWrapping};
use egui::{PointerButton, Ui, vec2};

use super::super::super::super::data::models::{
    Animation, BlockKind, Check, Condition, Effect, Noise, ObjectId, PageWay, ReadyNoise, Recipe,
};
use super::super::super::state::Piece;
use super::super::names::block_names::{
    BlockLists, EVENT_SWATCH, block_name, block_swatch, event_name, events_of,
};
use super::block_shape::BlockShape;
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiMotion, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiSwatch, YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{YuragiFocusRing, YuragiText};

/// The pieces that can be taken, by groups.
pub struct BlockPalette;

/// What a person did with one of them.
pub enum Taken {
    /// It goes after the chosen one.
    Added(Piece),
    Dragged(Piece, egui::Vec2),
}

impl BlockPalette {
    pub fn show(ui: &mut Ui, lists: &BlockLists<'_>, source: ObjectId) -> Option<Taken> {
        let texts = lists.texts;
        let mut taken = None;
        let events = events_of(lists.is_part(source));
        let events: Vec<_> = events
            .map(|event| (event_name(event, texts), EVENT_SWATCH, Piece::Event(event)))
            .collect();
        group(ui, texts, texts.blocks_events, &events, &mut taken);
        for (title, kinds) in groups(lists, source) {
            let pieces = kinds
                .into_iter()
                .map(|kind| (block_name(&kind, texts), block_swatch(&kind), Piece::New(kind)));
            group(ui, texts, title, &pieces.collect::<Vec<_>>(), &mut taken);
        }
        taken
    }
}

fn group(
    ui: &mut Ui,
    texts: &YuragiTexts,
    title: &str,
    pieces: &[(&str, YuragiSwatch, Piece)],
    taken: &mut Option<Taken>,
) {
    if pieces.is_empty() {
        return;
    }
    YuragiText::new(title, YuragiTypography::LABEL).show(ui);
    for (name, swatch, piece) in pieces {
        let size = vec2(ui.available_width(), YuragiSizes::CONTROL_SMALL);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, texts.blocks_add(name))
        });
        let brick = BlockShape::begin(ui);
        brick.end(ui.painter(), rect, *swatch, response.hovered());
        let font = YuragiTypography::CAPTION.font();
        let color = swatch.colors(YuragiTheme::current(ui.ctx())).text;
        let mut words = LayoutJob::simple_singleline((*name).to_owned(), font, color);
        words.wrap = TextWrapping::truncate_at_width(rect.width() - 2.0 * YuragiSpacing::GAP_8);
        let words = ui.painter().layout_job(words);
        let corner = rect.left_center() + vec2(YuragiSpacing::GAP_8, -words.size().y / 2.0);
        ui.painter().galley(corner, words, color);
        let surface = YuragiColors::of(ui.ctx()).surface;
        YuragiFocusRing::show_over_drawing(ui, &response, YuragiRadius::CONTROL, surface);
        if response.clicked() {
            *taken = Some(Taken::Added(piece.clone()));
        }
        if response.drag_started_by(PointerButton::Primary)
            && let Some(pointer) = ui.input(|input| input.pointer.press_origin())
        {
            *taken = Some(Taken::Dragged(piece.clone(), pointer - rect.min));
        }
    }
    ui.add_space(YuragiSpacing::GAP_4);
}

/// The pieces that make sense for this diagram, each one ready to work.
fn groups<'a>(lists: &BlockLists<'a>, source: ObjectId) -> [(&'a str, Vec<BlockKind>); 5] {
    let texts = lists.texts;
    let parts = lists.objects.iter().filter(|object| object.is_part);
    let part = parts.map(|object| object.id).max_by_key(|id| u8::from(*id != source));
    let half = YuragiCanvas::LEVEL_FULL / 2.0;
    let seconds = YuragiMotion::NORMAL;
    let on_part = |target| {
        let effects =
            [Effect::Toggle, Effect::TurnOn, Effect::TurnOff, Effect::Copy, Effect::SetLevel(half)];
        effects.map(|effect| BlockKind::Do { target, effect }).to_vec()
    };
    let look = [Effect::Paint(YuragiSwatch::Amber), Effect::Show, Effect::Hide];
    let animate = Effect::Animate(Animation::new(Recipe::Pulse, seconds));
    let sound = Effect::Sound { noise: Noise::Ready(ReadyNoise::Pop), volume: Noise::VOLUME };
    let curve = YuragiCurve::EASE_IN_OUT;
    let other = lists.objects.iter().map(|object| object.id).find(|id| *id != source);
    let morph = other.map(|into| BlockKind::Do {
        target: source,
        effect: Effect::Morph { into, seconds, curve },
    });
    let state = lists.states(source).get(1).map(|(state, _)| BlockKind::Do {
        target: source,
        effect: Effect::GoTo { state: *state, seconds, curve },
    });
    let walks = [
        Effect::NextState { seconds, curve },
        Effect::PreviousState { seconds, curve },
        Effect::EachState { seconds, rests: YuragiMotion::UNFOLDED_RESTS, curve },
    ];
    let walks = walks.map(|effect| BlockKind::Do { target: source, effect });
    let walks = walks.into_iter().filter(|_| state.is_some());
    let walks: Vec<_> = walks.collect();
    let by = [YuragiCanvas::NEIGHBOR_GAP, 0.0];
    let motion = [
        BlockKind::Move { target: source, by, seconds, curve },
        BlockKind::Do { target: source, effect: animate },
    ];
    let condition = part.map(|object| Condition { object, check: Check::IsOn });
    let choices = condition.into_iter().flat_map(|condition| {
        [None, Some(Vec::new())].map(|otherwise| BlockKind::If {
            condition,
            blocks: Vec::new(),
            otherwise,
        })
    });
    let turns = lists.pages.first().map(|_| BlockKind::Turn { to: PageWay::Next });
    let control = [
        BlockKind::Wait { seconds: 1.0 },
        BlockKind::Repeat { times: 3, blocks: Vec::new() },
        BlockKind::Forever { blocks: Vec::new() },
    ];
    [
        (texts.blocks_motion, motion.into_iter().chain(state).chain(walks).chain(morph).collect()),
        (texts.blocks_sounds, vec![BlockKind::Do { target: source, effect: sound }]),
        (texts.blocks_look, look.map(|effect| BlockKind::Do { target: source, effect }).to_vec()),
        (texts.blocks_parts, part.map(on_part).unwrap_or_default()),
        (texts.blocks_control, control.into_iter().chain(choices).chain(turns).collect()),
    ]
}
