//! How things are called, on the screen and by a screen reader.

use super::super::super::data::models::{Connector, Diagram, Shape, ShapeKind};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::YuragiSwatch;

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

pub fn shape_name(shape: &Shape, texts: &YuragiTexts) -> String {
    let kind = kind_name(shape.kind, texts);
    if shape.text.is_empty() { kind.to_owned() } else { texts.editor_named(kind, &shape.text) }
}

pub fn connector_name(one: &Connector, diagram: &Diagram, texts: &YuragiTexts) -> String {
    let end = |id| {
        diagram.shape(id).map_or("", |shape| {
            if shape.text.is_empty() { kind_name(shape.kind, texts) } else { &shape.text }
        })
    };
    texts.editor_connector_named(end(one.from), end(one.to))
}
