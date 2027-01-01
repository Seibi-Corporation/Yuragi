use super::super::super::super::data::models::{
    BlockKind, Check, Effect, Event, Noise, ObjectId, PageWay, SavedCurve,
};
use super::super::motion::animation_fields::MoveChoice;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::YuragiSwatch;
use crate::core::widgets::YuragiChoice;

/// What the lists inside the pieces offer.
pub struct BlockLists<'a> {
    pub texts: &'a YuragiTexts,
    pub objects: &'a [BlockObject],
    pub curves: &'a [SavedCurve],
    pub moves: &'a [YuragiChoice<'a, MoveChoice>],
    /// The sounds of the app, and the ones of the diagram.
    pub noises: &'a [YuragiChoice<'a, Noise>],
    /// Where a piece can go: the one after, the one before, and each one.
    pub pages: &'a [YuragiChoice<'a, PageWay>],
}

/// An object of the lists.
pub struct BlockObject {
    pub id: ObjectId,
    pub name: String,
    pub is_part: bool,
    /// The ones of its widget, with their names.
    pub states: Vec<(u32, String)>,
}

impl BlockLists<'_> {
    #[must_use]
    pub fn name(&self, id: ObjectId) -> &str {
        let object = self.objects.iter().find(|object| object.id == id);
        object.map_or("", |object| object.name.as_str())
    }

    #[must_use]
    pub fn is_part(&self, id: ObjectId) -> bool {
        self.objects.iter().any(|object| object.id == id && object.is_part)
    }

    /// The states of an object, without the ones that are alone.
    #[must_use]
    pub fn states(&self, id: ObjectId) -> &[(u32, String)] {
        let object = self.objects.iter().find(|object| object.id == id);
        object
            .map(|object| object.states.as_slice())
            .filter(|all| all.len() > 1)
            .unwrap_or_default()
    }

    /// What a piece does and to whom, in few words.
    #[must_use]
    pub fn describe(&self, kind: &BlockKind) -> String {
        let action = block_name(kind, self.texts);
        if let BlockKind::Do { effect: Effect::Sound { noise, .. }, .. } = kind {
            let name = self.noises.iter().find(|one| one.value == *noise);
            return self.texts.blocks_piece(action, name.map(|one| one.label).unwrap_or_default());
        }
        if let BlockKind::Turn { to } = kind {
            let page = self.pages.iter().find(|one| one.value == *to);
            return self.texts.blocks_piece(action, page.map(|one| one.label).unwrap_or_default());
        }
        let object = kind.objects().first().map(|id| self.name(*id));
        object.map_or_else(|| action.to_owned(), |object| self.texts.blocks_piece(action, object))
    }
}

pub const fn block_name(kind: &BlockKind, texts: &YuragiTexts) -> &'static str {
    match kind {
        BlockKind::Do { effect, .. } => effect_name(*effect, texts),
        BlockKind::Move { .. } => texts.blocks_move,
        BlockKind::Wait { .. } => texts.blocks_wait,
        BlockKind::Repeat { .. } => texts.blocks_repeat,
        BlockKind::Forever { .. } => texts.blocks_forever,
        BlockKind::Turn { .. } => texts.pages_go,
        BlockKind::If { otherwise: None, .. } => texts.blocks_if,
        BlockKind::If { otherwise: Some(_), .. } => texts.blocks_if_else,
    }
}

pub const fn effect_name(effect: Effect, texts: &YuragiTexts) -> &'static str {
    match effect {
        Effect::TurnOn => texts.blocks_turn_on,
        Effect::TurnOff => texts.blocks_turn_off,
        Effect::Toggle => texts.blocks_toggle,
        Effect::Copy => texts.blocks_copy,
        Effect::SetLevel(_) => texts.blocks_set_level,
        Effect::Paint(_) => texts.blocks_paint,
        Effect::Show => texts.blocks_show,
        Effect::Hide => texts.blocks_hide,
        Effect::Animate(_) => texts.blocks_animate,
        Effect::Sound { .. } => texts.blocks_sound,
        Effect::Morph { .. } => texts.blocks_morph,
        Effect::GoTo { .. } => texts.blocks_go_to,
        Effect::NextState { .. } => texts.blocks_next_state,
        Effect::PreviousState { .. } => texts.blocks_previous_state,
        Effect::EachState { .. } => texts.blocks_each_state,
    }
}

pub const fn event_name(event: Event, texts: &YuragiTexts) -> &'static str {
    match event {
        Event::Pressed => texts.editor_pressed,
        Event::TurnedOn => texts.editor_turned_on,
        Event::TurnedOff => texts.editor_turned_off,
        Event::Changed => texts.editor_changed,
        Event::Started => texts.editor_started,
        Event::Dragged => texts.editor_dragged,
        Event::Dropped => texts.editor_dropped,
    }
}

pub const fn check_name(check: Check, texts: &YuragiTexts) -> &'static str {
    match check {
        Check::IsOn => texts.editor_is_on,
        Check::IsOff => texts.editor_is_off,
        Check::Above(_) => texts.editor_above,
        Check::Below(_) => texts.editor_below,
    }
}

/// The events of a figure have no level that can change.
pub fn events_of(is_part: bool) -> impl Iterator<Item = Event> {
    let all = Event::ALL.into_iter();
    all.filter(move |event| is_part || event.is_of_all())
}

/// Each group of pieces has its color, besides its name.
pub const fn block_swatch(kind: &BlockKind) -> YuragiSwatch {
    match kind {
        BlockKind::Do { effect: Effect::Paint(_) | Effect::Show | Effect::Hide, .. } => {
            YuragiSwatch::Crimson
        }
        BlockKind::Do {
            effect:
                Effect::Animate(_)
                | Effect::Morph { .. }
                | Effect::GoTo { .. }
                | Effect::NextState { .. }
                | Effect::PreviousState { .. }
                | Effect::EachState { .. },
            ..
        }
        | BlockKind::Move { .. } => YuragiSwatch::Vermilion,
        BlockKind::Do { effect: Effect::Sound { .. }, .. } => YuragiSwatch::Amber,
        BlockKind::Do { .. } => YuragiSwatch::Green,
        _ => YuragiSwatch::Blue,
    }
}

pub const EVENT_SWATCH: YuragiSwatch = YuragiSwatch::Amber;
