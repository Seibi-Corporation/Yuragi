//! One part of a sheet: what it is, and how it is set.

use std::str::FromStr;

use egui::Rect;
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::{Error, StrDeserializer};

use super::super::super::models::{Chip, ChipKind, Diagram, ObjectId, ShapeKind};
use super::{Use, inside};
use crate::core::theme::YuragiSwatch;

/// Adds the part that these words tell: its kind, and then `what=how`.
/// The names with capital letters are seen, and they are the lines that come in
/// and out when the circuit is a part.
pub fn add(diagram: &mut Diagram, name: &str, words: &[&str], place: Use) -> Option<ObjectId> {
    let (kind, settings) = words.split_first()?;
    let is_seen = name.starts_with(|letter: char| letter.is_ascii_uppercase());
    let figure = match *kind {
        "switch" => Some(ShapeKind::Switch),
        "lamp" => Some(ShapeKind::Lamp),
        _ => None,
    };
    let id = if let Some(figure) = figure {
        diagram.add(figure, Rect::from_min_size(egui::Pos2::ZERO, figure.size()), paint(figure))
    } else if let Some(other) = kind.strip_prefix('+') {
        let id = diagram.add_part(inside(other)?, egui::Pos2::ZERO);
        if let Some(shape) = diagram.shape_mut(id) {
            shape.text = other.replace('_', " ").to_uppercase();
        }
        return Some(id);
    } else {
        let read: StrDeserializer<'_, Error> = kind.into_deserializer();
        let mut chip = Chip::new(ChipKind::deserialize(read).ok()?);
        let mut cells = Vec::new();
        for setting in settings {
            let (what, how) = setting.split_once('=')?;
            match what {
                "bits" => chip.bits = number(how)?,
                "inputs" => chip.inputs = number(how)?,
                "choice" => chip.choice = number(how)?,
                "wide" => chip.wide = number(how)?,
                "hertz" => chip.hertz = number(how)?,
                "value" => chip.value = number(how)?,
                "cells" => cells = how.split(',').map(number).collect::<Option<_>>()?,
                _ => return None,
            }
        }
        if place == Use::Part && is_seen {
            chip = end(chip);
        }
        let id = diagram.add(
            ShapeKind::Chip,
            Rect::from_min_size(egui::Pos2::ZERO, chip.size()),
            YuragiSwatch::default(),
        );
        diagram.set_chip(id, chip);
        if let Some(shape) = diagram.shape_mut(id) {
            shape.cells = cells;
        }
        id
    };
    if is_seen && let Some(shape) = diagram.shape_mut(id) {
        name.clone_into(&mut shape.text);
    }
    Some(id)
}

fn number<T: FromStr>(text: &str) -> Option<T> {
    text.parse().ok()
}

fn paint(figure: ShapeKind) -> YuragiSwatch {
    if figure == ShapeKind::Lamp { YuragiSwatch::Amber } else { YuragiSwatch::default() }
}

/// What a person touches or sees in an open circuit is only a line in a part.
fn end(chip: Chip) -> Chip {
    let is_reversed = match chip.kind {
        ChipKind::Dip | ChipKind::Clock => true,
        ChipKind::Digits => false,
        _ => return chip,
    };
    Chip { bits: chip.bits, is_reversed, ..Chip::new(ChipKind::Tunnel) }
}
