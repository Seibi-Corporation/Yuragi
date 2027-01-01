//! Takes a story apart, into loose pieces that a person can change: each scene
//! is a state of them, and they go from one to another by themselves.

use std::collections::BTreeMap;

use egui::{Pos2, Rect, Vec2};

use super::super::models::{
    Block, BlockKind, Connector, ConnectorLook, Diagram, Effect, Event, Label, LineWay, ObjectId,
    Shape, ShapeKind, Slot, Story, Tech, Tip,
};
use super::stories::{Figure, STORY_SIZE, Scene, Token, scenes};
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiCanvas, YuragiMotion, YuragiSwatch};

/// What is written in the pieces, in the language of the app.
pub struct UnfoldWords<'a> {
    pub label: &'a dyn Fn(Label) -> &'static str,
    /// The name of a state, from its number.
    pub step: &'a dyn Fn(usize) -> String,
}

/// The pieces of a story, around the point zero.
#[must_use]
pub fn unfold(story: &Story, words: &UnfoldWords<'_>) -> Diagram {
    let scenes = scenes(story);
    let mut diagram = Diagram::default();
    let mut first: BTreeMap<u32, &Token> = BTreeMap::new();
    for token in scenes.iter().flat_map(|scene| &scene.tokens) {
        first.entry(token.key).or_insert(token);
    }
    // The places go behind what moves over them.
    let mut order: Vec<_> = first.values().collect();
    order.sort_by_key(|token| token.figure != Figure::Frame);
    let mut pieces = BTreeMap::new();
    for token in order {
        let id = diagram.add(kind(token.figure), frame(token), YuragiSwatch::Paper);
        if let Some(shape) = diagram.shape_mut(id) {
            dress(shape, token, words);
            if let (Figure::Picture, Some(label)) = (token.figure, token.label) {
                shape.tech = Some(Tech::thing((words.label)(label), label));
            }
        }
        pieces.insert(token.key, id);
    }
    let all: Vec<_> = diagram.shapes().iter().map(|shape| shape.id).collect();
    diagram.group(&all);
    for (step, scene) in scenes.iter().enumerate() {
        if step > 0 {
            diagram.add_state(&all, &(words.step)(step));
        }
        for (key, id) in &pieces {
            let token = scene.tokens.iter().find(|token| token.key == *key);
            let Some(shape) = diagram.shape_mut(*id) else { continue };
            shape.set_away(token.is_none());
            if let Some(token) = token {
                dress(shape, token, words);
            }
        }
    }
    // After the states: a new one would be like the one before.
    join(&mut diagram, &scenes, &pieces);
    diagram.show_state(&all, 0);
    if let Some(first) = all.first() {
        walk(&mut diagram, *first);
    }
    diagram
}

const fn kind(figure: Figure) -> ShapeKind {
    match figure {
        Figure::Box | Figure::Pill => ShapeKind::Rounded,
        Figure::Round => ShapeKind::Ellipse,
        Figure::Words => ShapeKind::Text,
        Figure::Frame => ShapeKind::Rectangle,
        Figure::Picture => ShapeKind::Tech,
    }
}

fn frame(token: &Token) -> Rect {
    let unit = YuragiCanvas::UNFOLDED;
    let middle = Vec2::from(STORY_SIZE) / 2.0;
    let center = (Pos2::from(token.place) - middle).to_vec2() * unit;
    let size = Vec2::from(token.size);
    let size = match token.figure {
        Figure::Pill => size * YuragiCanvas::UNFOLDED_PILL,
        Figure::Picture => Vec2::splat((size.min_elem() * unit).min(YuragiCanvas::TECH[0])),
        _ => size * unit,
    };
    Rect::from_center_size(center.to_pos2(), size)
}

fn dress(shape: &mut Shape, token: &Token, words: &UnfoldWords<'_>) {
    shape.frame = frame(token);
    shape.swatch = token.tone.swatch();
    if token.figure != Figure::Picture {
        let label = token.label.map(words.label);
        shape.text = label.map_or_else(|| token.words.clone(), ToOwned::to_owned);
    }
}

/// Each line once, with the states where it is not there.
fn join(diagram: &mut Diagram, scenes: &[Scene], pieces: &BTreeMap<u32, ObjectId>) {
    let mut lines: Vec<(u32, u32)> = Vec::new();
    for link in scenes.iter().flat_map(|scene| &scene.links) {
        if !lines.contains(&(link.from, link.to)) {
            lines.push((link.from, link.to));
        }
    }
    for (from, to) in lines {
        let found = |scene: &Scene| {
            scene.links.iter().find(|link| (link.from, link.to) == (from, to)).copied()
        };
        let Some(link) = scenes.iter().find_map(found) else { continue };
        let ends = pieces.get(&from).copied().zip(pieces.get(&to).copied());
        let Some((from, to)) = ends else { continue };
        let away = (0..).zip(scenes).filter(|(_, scene)| found(scene).is_none());
        let look = ConnectorLook {
            end: Some(if link.has_head { Tip::Arrow } else { Tip::None }),
            way: LineWay::Straight,
            words: if link.cost > 0 { link.cost.to_string() } else { String::new() },
            away: away.map(|(step, _)| step).collect(),
            ..ConnectorLook::default()
        };
        let id = ObjectId::default();
        diagram.join(Connector { id, from, to, from_pin: None, to_pin: None, look });
    }
}

/// While it is used, it goes through its states, and it begins again.
fn walk(diagram: &mut Diagram, source: ObjectId) {
    let (seconds, rests) = (YuragiMotion::UNFOLDED_MOVES, YuragiMotion::UNFOLDED_RESTS);
    let effect = Effect::EachState { seconds, rests, curve: YuragiCurve::EASE_IN_OUT };
    let blocks =
        vec![Block { id: ObjectId::default(), kind: BlockKind::Do { target: source, effect } }];
    let script = diagram.add_script(source, Event::Started);
    // First, a while to see how it is.
    let pieces = [BlockKind::Wait { seconds: rests }, BlockKind::Forever { blocks }];
    for (index, kind) in pieces.into_iter().enumerate() {
        diagram.add_block(Slot { script, within: None, index }, kind);
    }
}
