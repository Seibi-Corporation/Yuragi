use std::collections::{BTreeMap, BTreeSet};

use egui::Rect;
use serde::Serialize;

use super::super::super::super::data::models::{
    BlockKind, Diagram, Effect, ObjectId, Pose, Shape, ShapeKind, TrickKind, TrickWay,
};
use super::web_camera::WebCamera;
use crate::core::errors::Failure;
use crate::core::theme::{YuragiMotion, YuragiSwatch};

/// What the scripts can change of each object.
#[derive(Default)]
pub struct Used {
    pub paints: BTreeMap<ObjectId, Vec<YuragiSwatch>>,
    /// Who takes the figure of whom.
    morphs: BTreeSet<(ObjectId, ObjectId)>,
}

impl Used {
    pub fn of(page: &Diagram) -> Self {
        let mut used = Self::default();
        for script in page.scripts() {
            script.visit(&mut |block| match block.kind {
                BlockKind::Do { target, effect: Effect::Paint(swatch) } => {
                    let paints = used.paints.entry(target).or_default();
                    if !paints.contains(&swatch) {
                        paints.push(swatch);
                    }
                }
                BlockKind::Do { target, effect: Effect::Morph { into, .. } } => {
                    used.morphs.insert((target, into));
                }
                _ => {}
            });
        }
        used
    }

    /// The figures that an object can take, and whose they are. In a group,
    /// each one takes the one in the same place of the other.
    pub fn figures(&self, page: &Diagram, shape: &Shape) -> Vec<(ObjectId, Shape)> {
        let figure = |(target, into): &(ObjectId, ObjectId)| {
            let (before, after) = (page.group_of(*target), page.group_of(*into));
            let place = before.iter().position(|id| *id == shape.id)?;
            let around = |ids: &[ObjectId]| {
                let frames = ids.iter().filter_map(|id| Some(page.shape(*id)?.frame));
                frames.reduce(Rect::union)
            };
            let by = around(&before)?.center() - around(&after)?.center();
            let mut seen = shape.clone();
            match after.get(place).and_then(|id| page.shape(*id)) {
                Some(look) => {
                    seen.frame = look.frame.translate(by);
                    seen.take_figure(look);
                    seen.text.clone_from(&look.text);
                }
                None => seen.set_away(true),
            }
            Some((*into, seen))
        };
        self.morphs.iter().filter_map(figure).collect()
    }
}

/// How each object is along the timeline.
#[derive(Serialize)]
pub struct WebFilm {
    ms: f32,
    things: BTreeMap<u32, Vec<[f32; 6]>>,
}

pub fn film(page: &Diagram) -> Option<WebFilm> {
    let film = page.film();
    if film.tracks.is_empty() {
        return None;
    }
    let count = (film.seconds * YuragiMotion::WEB_FRAMES).ceil().max(1.0) as u16;
    let things = page.shapes().iter().filter(|shape| film.track(shape.id).is_some());
    let things = things.map(|shape| {
        let poses = (0..=count).map(|index| {
            let time = film.seconds * f32::from(index) / f32::from(count);
            let pose = film.pose(shape.id, time, shape.frame.size(), page.animations());
            short(pose.unwrap_or(Pose::STILL))
        });
        (shape.id.0, poses.collect())
    });
    Some(WebFilm { ms: film.seconds * YuragiMotion::SECOND, things: things.collect() })
}

/// A connector, for each state of the widgets that it joins.
pub fn lines_of(
    camera: &mut WebCamera,
    page: &Diagram,
    id: ObjectId,
    ends: [ObjectId; 2],
) -> Result<BTreeMap<String, String>, Failure> {
    let groups = ends.map(|end| page.group_of(end));
    let states = [0, 1].map(|end| page.states(&groups[end]));
    let is_same = groups[0] == groups[1];
    let mut looks = BTreeMap::new();
    for from in &states[0] {
        for to in states[1].iter().filter(|to| !is_same || to.id == from.id) {
            let mut there = page.clone();
            there.show_state(&groups[0], from.id);
            there.show_state(&groups[1], to.id);
            let key = [from.id, to.id].map(|state| state.to_string()).join("|");
            looks.insert(key, camera.line(&there, id)?);
        }
    }
    Ok(looks)
}

/// A widget with states has a number, also when it is only one figure.
pub fn group_id(page: &Diagram, shape: &Shape) -> Option<i64> {
    let alone = || -i64::from(shape.id.0) - 1;
    match shape.group {
        Some(group) => Some(i64::from(group)),
        None => (page.states(&[shape.id]).len() > 1).then(alone),
    }
}

/// The levels that are drawn. Between two of them, the nearest one is seen.
pub fn levels(shape: &Shape) -> Vec<f32> {
    let steps: u8 = match shape.kind {
        ShapeKind::Switch => 1,
        ShapeKind::Lamp => 5,
        ShapeKind::Slider | ShapeKind::Meter => 20,
        ShapeKind::Story | ShapeKind::Plan => 50,
        _ => return vec![shape.level],
    };
    (0..=steps).map(|step| Shape::FULL * f32::from(step) / f32::from(steps)).collect()
}

/// It puts the figure together: what a page cannot do piece by piece comes
/// little by little.
pub const fn comes(kind: TrickKind) -> bool {
    matches!(kind.way(), TrickWay::Pieces) && !matches!(kind, TrickKind::Ripple | TrickKind::Glitch)
}

/// As the page writes its numbers.
pub fn number(level: f32) -> String {
    short_one(level).to_string()
}

pub fn short(pose: Pose) -> [f32; 6] {
    pose.numbers().map(short_one)
}

/// With no more decimals than what is seen.
fn short_one(number: f32) -> f32 {
    (number * YuragiMotion::SECOND).round() / YuragiMotion::SECOND
}
