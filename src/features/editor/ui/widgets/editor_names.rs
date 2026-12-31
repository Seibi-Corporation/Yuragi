//! How things are called, on the screen and by a screen reader.

use super::super::super::data::models::{Connector, Diagram, ObjectId, Recipe, Shape, ShapeKind};
use super::super::super::data::services::{MotionProblem, MotionProblemKind};
use super::chip_names::chip_name;
use crate::core::l10n::YuragiTexts;
use crate::core::motion::YuragiCurve;
use crate::core::theme::{YuragiBackdrop, YuragiSwatch};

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
        ShapeKind::Switch => texts.editor_switch,
        ShapeKind::Button => texts.editor_button,
        ShapeKind::Slider => texts.editor_slider,
        ShapeKind::Lamp => texts.editor_lamp,
        ShapeKind::Meter => texts.editor_meter,
    }
}

pub const fn swatch_name(swatch: YuragiSwatch, texts: &YuragiTexts) -> &'static str {
    match swatch {
        YuragiSwatch::Paper => texts.editor_paper,
        YuragiSwatch::Vermilion => texts.editor_vermilion,
        YuragiSwatch::Amber => texts.editor_amber,
        YuragiSwatch::Green => texts.editor_green,
        YuragiSwatch::Blue => texts.editor_blue,
        YuragiSwatch::Crimson => texts.editor_crimson,
        YuragiSwatch::Ink => texts.editor_ink,
    }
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

/// What a shape is. A photo is one with any cut.
pub const fn figure_name(shape: &Shape, texts: &YuragiTexts) -> &'static str {
    if let Some(chip) = &shape.chip {
        return chip_name(chip.kind, texts);
    }
    if shape.picture.is_some() { texts.editor_picture } else { kind_name(shape.kind, texts) }
}

pub fn shape_name(shape: &Shape, texts: &YuragiTexts) -> String {
    let kind = figure_name(shape, texts);
    match [&shape.name, &shape.text].into_iter().find(|words| !words.is_empty()) {
        Some(words) => texts.editor_named(kind, words),
        // A circuit has many of the same.
        None if shape.chip.is_some() => short_name(shape, texts),
        None => kind.to_owned(),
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
    } else if shape.text.is_empty() {
        texts.editor_numbered(figure_name(shape, texts), &shape.id.0.to_string())
    } else {
        shape.text.clone()
    }
}

pub fn connector_name(one: &Connector, diagram: &Diagram, texts: &YuragiTexts) -> String {
    let end = |id| {
        diagram.shape(id).map_or_else(String::new, |shape| {
            if shape.chip.is_some() {
                short_name(shape, texts)
            } else if shape.text.is_empty() {
                figure_name(shape, texts).to_owned()
            } else {
                shape.text.clone()
            }
        })
    };
    texts.editor_connector_named(&end(one.from), &end(one.to))
}

pub const fn recipe_name(recipe: Recipe, texts: &YuragiTexts) -> &'static str {
    match recipe {
        Recipe::Fade => texts.editor_fade,
        Recipe::Pop => texts.editor_pop,
        Recipe::Slide => texts.editor_slide,
        Recipe::Drop => texts.editor_drop,
        Recipe::Jelly => texts.editor_jelly,
        Recipe::Pulse => texts.editor_pulse,
        Recipe::Shake => texts.editor_shake,
        Recipe::Spin => texts.editor_spin,
        Recipe::Flip => texts.editor_flip,
        Recipe::Blink => texts.editor_blink,
        // Its name is the one that the person gave it.
        Recipe::Own(_) => texts.editor_curve_own,
    }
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
    }
}
