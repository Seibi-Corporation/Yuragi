//! How things are called, on the screen and by a screen reader.

use super::super::super::super::data::models::{
    Connector, Diagram, ObjectId, Recipe, Shape, ShapeKind, Tip,
};
use super::super::super::super::data::services::{MotionProblem, MotionProblemKind};
use super::chip_names::chip_name;
use super::cube_names::cube_name;
use super::story_names::story_name;
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiBackdrop, YuragiDress, YuragiSwatch};

pub const fn kind_name(kind: ShapeKind, texts: &YuragiTexts) -> &'static str {
    match kind {
        ShapeKind::Rectangle => texts.editor_rectangle,
        ShapeKind::Rounded => texts.editor_rounded,
        ShapeKind::Ellipse => texts.editor_ellipse,
        ShapeKind::Diamond => texts.editor_diamond,
        ShapeKind::Parallelogram => texts.editor_parallelogram,
        ShapeKind::Triangle => texts.editor_triangle,
        ShapeKind::Cylinder => texts.editor_cylinder,
        ShapeKind::Text => texts.editor_text,
        ShapeKind::Picture => texts.editor_picture,
        ShapeKind::Drawing => texts.editor_drawing,
        ShapeKind::Chip => texts.chips_panel_logic,
        ShapeKind::Cube => texts.cubes_panel,
        ShapeKind::Story => texts.stories_panel,
        ShapeKind::Tech => texts.techs_one,
        ShapeKind::Switch => texts.editor_switch,
        ShapeKind::Button => texts.editor_button,
        ShapeKind::Slider => texts.editor_slider,
        ShapeKind::Lamp => texts.editor_lamp,
        ShapeKind::Meter => texts.editor_meter,
        ShapeKind::Class => texts.uml_class,
        ShapeKind::Table => texts.uml_table,
        ShapeKind::Actor => texts.uml_actor,
        ShapeKind::Package => texts.uml_package,
        ShapeKind::Note => texts.uml_note,
        ShapeKind::Start => texts.uml_start,
        ShapeKind::Finish => texts.uml_finish,
        ShapeKind::Lifeline => texts.uml_lifeline,
        ShapeKind::Hexagon => texts.uml_hexagon,
        ShapeKind::Code => texts.code_one,
        ShapeKind::Plan => texts.plans_one,
        ShapeKind::Lane => texts.lanes_one,
        ShapeKind::LaneDown => texts.lanes_down,
    }
}

pub const fn swatch_name(swatch: YuragiSwatch, texts: &YuragiTexts) -> &'static str {
    swatch.name(texts)
}

pub const fn backdrop_name(backdrop: YuragiBackdrop, texts: &YuragiTexts) -> &'static str {
    match backdrop {
        YuragiBackdrop::Automatic => texts.editor_automatic,
        YuragiBackdrop::White => texts.editor_white,
        YuragiBackdrop::Vermilion => texts.editor_vermilion,
        YuragiBackdrop::Amber => texts.editor_amber,
        YuragiBackdrop::Green => texts.editor_green,
        YuragiBackdrop::Blue => texts.editor_blue,
        YuragiBackdrop::Crimson => texts.editor_crimson,
        YuragiBackdrop::Ink => texts.editor_ink,
    }
}

pub const fn dress_name(dress: YuragiDress, texts: &YuragiTexts) -> &'static str {
    match dress {
        YuragiDress::Yuragi => texts.editor_dress_yuragi,
        YuragiDress::Vivid => texts.editor_dress_vivid,
        YuragiDress::Pastel => texts.editor_dress_pastel,
        YuragiDress::Blueprint => texts.editor_dress_blueprint,
        YuragiDress::Chalkboard => texts.editor_dress_chalkboard,
        YuragiDress::Neon => texts.editor_dress_neon,
    }
}

/// What a shape is. A photo is one with any cut.
pub fn figure_name(shape: &Shape, texts: &YuragiTexts) -> &'static str {
    if let Some(cube) = &shape.cube {
        return cube_name(cube.kind, texts);
    }
    if let Some(story) = &shape.story {
        return story_name(story.kind, texts);
    }
    if shape.is_math() {
        return texts.math_title;
    }
    if let Some(chip) = &shape.chip {
        return chip_name(chip.kind, texts);
    }
    if shape.is_idea {
        return texts.ideas_one;
    }
    if shape.picture.is_some() { texts.editor_picture } else { kind_name(shape.kind, texts) }
}

pub fn shape_name(shape: &Shape, texts: &YuragiTexts) -> String {
    let kind = figure_name(shape, texts);
    match [shape.name.as_str(), words(shape)].into_iter().find(|words| !words.is_empty()) {
        Some(words) => texts.editor_named(kind, words),
        // A circuit has many of the same.
        None if shape.chip.is_some() => short_name(shape, texts),
        None => kind.to_owned(),
    }
}

/// What it says: its words, its formula, or the technology that it is.
fn words(shape: &Shape) -> &str {
    match (&shape.tech, shape.math()) {
        (_, Some(math)) => &math.text,
        (Some(tech), _) if shape.text.is_empty() => &tech.name,
        _ => shape.called(),
    }
}

/// The states of a widget, with the name of the first one.
pub fn state_names(diagram: &Diagram, ids: &[ObjectId], texts: &YuragiTexts) -> Vec<(u32, String)> {
    let states = diagram.states(ids).into_iter();
    let first = texts.editor_state_first;
    states.map(|tag| (tag.id, if tag.id == 0 { first.to_owned() } else { tag.name })).collect()
}

/// What tells an object from the others in a list.
pub fn short_name(shape: &Shape, texts: &YuragiTexts) -> String {
    if !shape.name.is_empty() {
        shape.name.clone()
    } else if words(shape).is_empty() {
        texts.editor_numbered(figure_name(shape, texts), &shape.id.0.to_string())
    } else {
        words(shape).to_owned()
    }
}

pub fn connector_name(one: &Connector, diagram: &Diagram, texts: &YuragiTexts) -> String {
    let end = |id| {
        diagram.shape(id).map_or_else(String::new, |shape| {
            if shape.chip.is_some() || shape.tech.is_some() {
                short_name(shape, texts)
            } else if shape.text.is_empty() {
                figure_name(shape, texts).to_owned()
            } else {
                shape.called().to_owned()
            }
        })
    };
    texts.editor_connector_named(&end(one.from), &end(one.to))
}

pub const fn recipe_name(recipe: Recipe, texts: &YuragiTexts) -> &'static str {
    recipe.name(texts)
}

/// The curves that come with the app.
pub const fn preset_curves(texts: &YuragiTexts) -> [(YuragiCurve, &'static str); 6] {
    [
        (YuragiCurve::LINEAR, texts.editor_linear),
        (YuragiCurve::EASE_IN, texts.editor_ease_in),
        (YuragiCurve::EASE_OUT, texts.editor_ease_out),
        (YuragiCurve::EASE_IN_OUT, texts.editor_ease_in_out),
        (YuragiCurve::OVERSHOOT, texts.editor_overshoot),
        (YuragiCurve::ANTICIPATE, texts.editor_anticipate),
    ]
}

/// What is wrong in the code of an animation, and how to fix it.
pub fn problem_text(problem: &MotionProblem, texts: &YuragiTexts) -> String {
    let line = &problem.line.to_string();
    match &problem.kind {
        MotionProblemKind::NoColon => texts.motion_no_colon(line),
        MotionProblemKind::Unknown(word, Some(other)) => texts.motion_perhaps(line, word, other),
        MotionProblemKind::Unknown(word, None) => texts.motion_unknown(line, word),
        MotionProblemKind::NoNumber(word) => texts.motion_no_number(line, word),
        MotionProblemKind::TooFar(word) => texts.motion_too_far(line, word),
        MotionProblemKind::Order => texts.motion_order(line),
        MotionProblemKind::TooMany => texts.motion_too_many(line),
        MotionProblemKind::Unexpected(word) => texts.motion_unexpected(line, word),
        MotionProblemKind::NotClosed => texts.motion_not_closed(line),
        MotionProblemKind::Unfinished => texts.motion_unfinished(line),
        MotionProblemKind::Takes(word, count) => texts.motion_takes(line, word, &count.to_string()),
        MotionProblemKind::Empty => texts.motion_empty.to_owned(),
        MotionProblemKind::NoObject(word) => texts.motion_no_object(line, word),
        MotionProblemKind::Loose => texts.motion_loose(line),
    }
}

pub const fn tip_name(tip: Tip, texts: &YuragiTexts) -> &'static str {
    match tip {
        Tip::None => texts.uml_tip_none,
        Tip::Arrow => texts.uml_tip_arrow,
        Tip::Open => texts.uml_tip_open,
        Tip::Triangle => texts.uml_tip_triangle,
        Tip::Diamond => texts.uml_tip_diamond,
        Tip::FilledDiamond => texts.uml_tip_filled_diamond,
        Tip::Circle => texts.uml_tip_circle,
        Tip::Cross => texts.uml_tip_cross,
        Tip::One => texts.uml_tip_one,
        Tip::Many => texts.uml_tip_many,
        Tip::OneOrMany => texts.uml_tip_one_or_many,
        Tip::ZeroOrOne => texts.uml_tip_zero_or_one,
        Tip::ZeroOrMany => texts.uml_tip_zero_or_many,
    }
}
