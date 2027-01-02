//! What a page of the internet has to know of a diagram.

use std::collections::BTreeMap;

use egui::{Rect, Vec2};
use serde::Serialize;
use serde_json::Value;

use super::super::super::super::data::models::{
    Animation, Diagram, Event, LineStyle, ObjectId, Pose, Shape, ShapeKind, Tip, TrickWay,
};
use super::super::super::super::data::services::story_steps;
use super::super::names::editor_names::shape_name;
use super::web_camera::WebCamera;
use super::web_parts::{Used, WebFilm, comes, film, group_id, levels, lines_of, number, short};
use crate::core::errors::Failure;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiMotion, YuragiSizes};

#[derive(Serialize)]
pub struct WebPage {
    id: u32,
    name: String,
    view: [f32; 4],
    shapes: Vec<WebShape>,
    lines: Vec<WebLine>,
    groups: Vec<WebGroup>,
    scripts: Vec<Value>,
    film: Option<WebFilm>,
}

/// The states of a widget, and the one that is seen first.
#[derive(Serialize)]
struct WebGroup {
    id: i64,
    now: u32,
    states: Vec<u32>,
}

#[derive(Serialize)]
struct WebLook {
    frame: [f32; 4],
    code: String,
    away: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WebShape {
    id: ObjectId,
    kind: ShapeKind,
    name: String,
    group: Option<i64>,
    level: f32,
    has_level: bool,
    levels: Vec<f32>,
    /// Somebody can press it, and take it to another place.
    does: bool,
    moves: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    web: Option<String>,
    /// How long it takes, when it is a story.
    ms: f32,
    entrance: Option<usize>,
    /// Each one by its state, its level, its color and whose figure it has.
    looks: BTreeMap<String, WebLook>,
}

#[derive(Serialize)]
struct WebLine {
    id: ObjectId,
    from: ObjectId,
    to: ObjectId,
    color: String,
    dash: &'static str,
    tip: bool,
    away: Vec<u32>,
    /// By the states of both ends.
    looks: BTreeMap<String, String>,
}

/// A movement, moment by moment.
#[derive(Serialize)]
pub struct WebAnimation {
    ms: f32,
    delay: f32,
    /// It is drawn as by a hand.
    writes: bool,
    frames: Vec<[f32; 6]>,
}

/// Collects what each page has. The movements are of all of them.
pub struct WebTeller {
    texts: &'static YuragiTexts,
    pub animations: Vec<WebAnimation>,
    known: Vec<Animation>,
}

/// More than this, a file would be too large to send.
const MOST_LOOKS: usize = 240;

impl WebTeller {
    pub const fn new(texts: &'static YuragiTexts) -> Self {
        Self { texts, animations: Vec::new(), known: Vec::new() }
    }

    pub fn page(
        &mut self,
        camera: &mut WebCamera,
        id: u32,
        name: &str,
        page: &Diagram,
    ) -> Result<WebPage, Failure> {
        let places = page.shapes().iter().flat_map(|shape| shape.places().collect::<Vec<_>>());
        let bounds = places
            .reduce(Rect::union)
            .unwrap_or(Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(YuragiSizes::WEB_MARGIN)));
        let view = bounds.expand(YuragiSizes::WEB_MARGIN).round();
        camera.look_at(view);
        let corner = view.min.to_vec2();
        let used = Used::of(page);
        let mut shapes = Vec::new();
        for shape in page.shapes() {
            shapes.push(self.shape(camera, page, shape, &used, corner)?);
        }
        let mut lines = Vec::new();
        for one in page.connectors() {
            lines.push(WebLine {
                id: one.id,
                from: one.from,
                to: one.to,
                color: camera.ink(page, one),
                dash: match one.look.line {
                    LineStyle::Dashed => "dashed",
                    LineStyle::Dotted => "dotted",
                    LineStyle::Solid | LineStyle::Thick => "",
                },
                tip: one.tips()[1] != Tip::None,
                away: one.look.away.clone(),
                looks: lines_of(camera, page, one.id, [one.from, one.to])?,
            });
        }
        let mut groups: BTreeMap<i64, WebGroup> = BTreeMap::new();
        for shape in page.shapes() {
            let (Some(id), ids) = (group_id(page, shape), page.group_of(shape.id)) else {
                continue;
            };
            groups.entry(id).or_insert_with(|| WebGroup {
                id,
                now: page.state_now(&ids).id,
                states: page.states(&ids).into_iter().map(|state| state.id).collect(),
            });
        }
        let scripts = page.scripts().iter().map(|script| {
            let mut value = serde_json::to_value(script).unwrap_or_default();
            self.bake(page, &mut value);
            value
        });
        Ok(WebPage {
            id,
            name: name.to_owned(),
            view: [0.0, 0.0, view.width(), view.height()],
            scripts: scripts.collect(),
            shapes,
            lines,
            groups: groups.into_values().collect(),
            film: film(page),
        })
    }

    fn shape(
        &mut self,
        camera: &mut WebCamera,
        page: &Diagram,
        shape: &Shape,
        used: &Used,
        corner: Vec2,
    ) -> Result<WebShape, Failure> {
        let group = page.group_of(shape.id);
        let levels = levels(shape);
        let mut looks = BTreeMap::new();
        let mut keep = |camera: &mut WebCamera, key: String, seen: &Shape| {
            if looks.len() < MOST_LOOKS && !looks.contains_key(&key) {
                let code = if seen.is_away() { String::new() } else { camera.thing(page, seen)? };
                let place = seen.frame.translate(-corner);
                let frame = [place.min.x, place.min.y, place.width(), place.height()];
                looks.insert(key, WebLook { frame, code, away: seen.is_away() });
            }
            Ok::<_, Failure>(())
        };
        let paints = used.paints.get(&shape.id);
        for state in page.states(&group) {
            let mut there = page.clone();
            there.show_state(&group, state.id);
            let Some(there) = there.shape(shape.id) else { continue };
            for level in &levels {
                let seen = Shape { level: *level, ..there.clone() };
                keep(camera, [&state.id.to_string(), &number(*level), "", ""].join("|"), &seen)?;
                for swatch in paints.into_iter().flatten() {
                    let name = serde_json::to_value(swatch).unwrap_or_default();
                    let name = name.as_str().unwrap_or_default().to_owned();
                    let key = [&state.id.to_string(), &number(*level), &name, ""].join("|");
                    keep(camera, key, &Shape { swatch: *swatch, ..seen.clone() })?;
                }
            }
        }
        for (into, seen) in used.figures(page, shape) {
            let now = page.state_now(&group).id.to_string();
            for level in &levels {
                let key = [&now, &number(*level), "", &into.0.to_string()].join("|");
                keep(camera, key, &Shape { level: *level, ..seen.clone() })?;
            }
        }
        let has_script =
            |when: &[Event]| page.scripts_of(shape.id).any(|script| when.contains(&script.when));
        let is_control = matches!(
            shape.kind,
            ShapeKind::Switch
                | ShapeKind::Button
                | ShapeKind::Slider
                | ShapeKind::Story
                | ShapeKind::Plan
        );
        let moves = has_script(&[Event::Dragged, Event::Dropped]);
        let steps = shape.story.as_ref().map(|story| story_steps(story) as f32 / story.pace);
        let steps = steps.or_else(|| shape.plan.as_ref().map(|_| YuragiMotion::PLAN_RUNS));
        Ok(WebShape {
            id: shape.id,
            kind: shape.kind,
            name: shape_name(shape, self.texts),
            group: group_id(page, shape),
            level: shape.level,
            has_level: shape.kind.has_level(),
            levels,
            web: shape.address(),
            does: is_control || moves || shape.address().is_some() || has_script(&[Event::Pressed]),
            moves,
            ms: steps.unwrap_or_default() * YuragiMotion::SECOND,
            entrance: shape.entrance.map(|entrance| self.movement(page, entrance)),
            looks,
        })
    }

    /// The place of a movement in the list. Each one goes only once.
    fn movement(&mut self, page: &Diagram, animation: Animation) -> usize {
        if let Some(known) = self.known.iter().position(|known| *known == animation) {
            return known;
        }
        let own = animation.own().and_then(|own| page.animations().get(&own));
        let pose = |time: f32| {
            own.map_or_else(|| Pose::of(&animation, time), |own| own.pose(animation.curve.at(time)))
        };
        let trick = pose(1.0 / 2.0).trick.map(|trick| trick.kind);
        let writes =
            trick.is_some_and(|kind| matches!(kind.way(), TrickWay::Draw | TrickWay::Write));
        let count = (animation.seconds * YuragiMotion::WEB_FRAMES)
            .ceil()
            .clamp(2.0, YuragiMotion::WEB_MOST);
        let frames = (0..=count as u16).map(|index| {
            let time = f32::from(index) / count;
            let pose = pose(time);
            // What a page cannot do piece by piece comes little by little.
            let opacity = if trick.is_some_and(comes) { time } else { pose.opacity };
            short(Pose { opacity, ..pose })
        });
        self.known.push(animation);
        self.animations.push(WebAnimation {
            ms: animation.seconds * YuragiMotion::SECOND,
            delay: animation.delay * YuragiMotion::SECOND,
            writes,
            frames: frames.collect(),
        });
        self.animations.len() - 1
    }

    /// Changes each movement of a script for its place in the list.
    fn bake(&mut self, page: &Diagram, value: &mut Value) {
        match value {
            Value::Object(parts) => {
                for (name, part) in parts.iter_mut() {
                    let animation = (name == "animate")
                        .then(|| serde_json::from_value::<Animation>(part.clone()).ok());
                    match animation.flatten() {
                        Some(animation) => *part = Value::from(self.movement(page, animation)),
                        None => self.bake(page, part),
                    }
                }
            }
            Value::Array(parts) => parts.iter_mut().for_each(|part| self.bake(page, part)),
            _ => {}
        }
    }
}
