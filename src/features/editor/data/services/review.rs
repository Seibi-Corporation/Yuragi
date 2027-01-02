//! What a second pair of eyes would say of a diagram.

use std::collections::HashSet;

use egui::{Color32, Rect, Vec2};

use super::super::models::{Diagram, ObjectId, Shape, ShapeKind};
use super::Sections;
use crate::core::theme::{YuragiCanvas, YuragiColors, YuragiTheme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FindingKind {
    /// Its words do not fit in it.
    Cut,
    /// Something covers all of it.
    Hidden,
    /// Two figures, one over a part of the other.
    Overlap,
    /// Words that are hard to read over what they have behind.
    Faint,
    /// The rest are joined, and this one is not.
    Loose,
    /// The rest have words, and this one does not.
    Empty,
    /// It should open a page that is not there.
    Lost,
}

impl FindingKind {
    /// It can be put right without asking anything.
    #[must_use]
    pub const fn has_fix(self) -> bool {
        matches!(self, Self::Cut | Self::Hidden | Self::Overlap)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub kind: FindingKind,
    /// The one that is wrong, and then the other one.
    pub ids: Vec<ObjectId>,
}

pub struct Review;

/// How many are enough to know that something is usual in a diagram.
const USUAL: usize = 3;
/// With more than these nobody would read the list.
const MOST: usize = 200;

impl Review {
    /// `height` is how tall a figure has to be for its words.
    #[must_use]
    pub fn of(
        diagram: &Diagram,
        theme: YuragiTheme,
        height: impl Fn(&Shape) -> f32,
    ) -> Vec<Finding> {
        let shapes: Vec<&Shape> = diagram
            .shapes()
            .iter()
            .map(AsRef::as_ref)
            .filter(|shape| !shape.is_away() && shape.cube.is_none())
            .collect();
        let mut found = Vec::new();
        let mut add = |kind, ids: &[ObjectId]| found.push(Finding { kind, ids: ids.to_vec() });
        for shape in &shapes {
            let has_room = !shape.has_words_below() && !shape.text.trim().is_empty();
            if has_room && !shape.kind.is_lane() && height(shape) > shape.frame.height() + 1.0 {
                add(FindingKind::Cut, &[shape.id]);
            }
            let is_lost = !shape.web.trim().is_empty() && shape.address().is_none();
            let page = diagram.link_of(shape.id).map(|(_, way)| diagram.page_of(way));
            if is_lost || page == Some(None) {
                add(FindingKind::Lost, &[shape.id]);
            }
        }
        for (one, other) in Self::touching(&shapes) {
            match Self::together(one, other, theme) {
                Some(FindingKind::Hidden) => add(FindingKind::Hidden, &[one.id, other.id]),
                Some(kind) => add(kind, &[other.id, one.id]),
                None => {}
            }
        }
        let figures: Vec<&Shape> = shapes.iter().copied().filter(|shape| is_step(shape)).collect();
        let lines = diagram.connectors().iter();
        let joined: HashSet<_> = lines.flat_map(|one| [one.from, one.to]).collect();
        let grouped = |shape: &Shape| {
            diagram.group_of(shape.id).iter().any(|id| joined.contains(id) && *id != shape.id)
        };
        let (with, without): (Vec<&Shape>, Vec<&Shape>) =
            figures.iter().copied().partition(|shape| joined.contains(&shape.id) || grouped(shape));
        if with.len() >= USUAL && with.len() > without.len() {
            without.iter().for_each(|shape| add(FindingKind::Loose, &[shape.id]));
        }
        let (with, without): (Vec<&Shape>, Vec<&Shape>) =
            figures.iter().copied().partition(|shape| !shape.text.trim().is_empty());
        if with.len() >= USUAL && with.len() > without.len() {
            without.iter().for_each(|shape| add(FindingKind::Empty, &[shape.id]));
        }
        found.truncate(MOST);
        found
    }

    /// The pairs that touch, with the one that is below first.
    fn touching<'a>(shapes: &[&'a Shape]) -> Vec<(&'a Shape, &'a Shape)> {
        let mut all: Vec<(usize, &Shape)> =
            shapes.iter().copied().enumerate().filter(|(_, shape)| !shape.kind.is_lane()).collect();
        all.sort_by(|one, other| one.1.frame.left().total_cmp(&other.1.frame.left()));
        let mut pairs = Vec::new();
        for (index, (place, one)) in all.iter().enumerate() {
            let near = all[index + 1..].iter();
            for (other_place, other) in
                near.take_while(|(_, other)| other.frame.left() < one.frame.right())
            {
                if one.frame.intersects(other.frame) {
                    let is_below = place < other_place;
                    pairs.push(if is_below { (*one, *other) } else { (*other, *one) });
                }
                if pairs.len() > MOST * MOST {
                    return pairs;
                }
            }
        }
        pairs
    }

    fn together(below: &Shape, above: &Shape, theme: YuragiTheme) -> Option<FindingKind> {
        // The parts of a group are where the person wants them.
        if below.group.is_some() && below.group == above.group {
            return None;
        }
        let common = below.frame.intersect(above.frame);
        if above.kind == ShapeKind::Text {
            let ink = above.swatch.colors(theme).text;
            let is_over = below.frame.contains(above.frame.center()) && is_filled(below);
            let back = below.swatch.colors(theme).fill;
            let is_faint = YuragiColors::contrast(ink, back) < YuragiCanvas::READABLE;
            return (is_over && is_faint && ink != Color32::TRANSPARENT)
                .then_some(FindingKind::Faint);
        }
        if below.kind == ShapeKind::Text || holds(below) || holds(above) {
            return None;
        }
        if above.frame.contains_rect(below.frame) {
            return is_filled(above).then_some(FindingKind::Hidden);
        }
        // Something inside of another thing is there on purpose.
        if below.frame.contains_rect(above.frame) {
            return None;
        }
        let least = below.frame.area().min(above.frame.area());
        (common.area() > least * YuragiCanvas::OVERLAP).then_some(FindingKind::Overlap)
    }

    /// Puts one right, if it can.
    pub fn fix(diagram: &mut Diagram, finding: &Finding, height: impl Fn(&Shape) -> f32) {
        let Some(first) = finding.ids.first().copied() else { return };
        match finding.kind {
            FindingKind::Cut => {
                let Some(needs) = diagram.shape(first).map(height) else { return };
                let needs = (needs / YuragiCanvas::SNAP).ceil() * YuragiCanvas::SNAP;
                if let Some(shape) = diagram.shape_mut(first) {
                    let size = Vec2::new(shape.frame.width(), needs.max(shape.frame.height()));
                    shape.frame = Rect::from_center_size(shape.frame.center(), size);
                }
            }
            FindingKind::Hidden => diagram.bring_to_front(&[first]),
            FindingKind::Overlap => {
                let other = finding.ids.get(1).and_then(|id| diagram.shape(*id));
                let Some(still) = other.map(|shape| shape.frame) else { return };
                if let Some(shape) = diagram.shape_mut(first) {
                    let by = away(shape.frame, still);
                    shape.translate(by);
                }
            }
            _ => {}
        }
    }
}

/// The shortest way out of another one, with some room between.
fn away(one: Rect, still: Rect) -> Vec2 {
    let gap = YuragiCanvas::SNAP;
    let ways = [
        Vec2::new(still.right() - one.left() + gap, 0.0),
        Vec2::new(still.left() - one.right() - gap, 0.0),
        Vec2::new(0.0, still.bottom() - one.top() + gap),
        Vec2::new(0.0, still.top() - one.bottom() - gap),
    ];
    ways.into_iter().min_by(|a, b| a.length().total_cmp(&b.length())).unwrap_or_default()
}

/// A box for other things.
const fn holds(shape: &Shape) -> bool {
    matches!(shape.kind, ShapeKind::Package | ShapeKind::Lifeline)
}

fn is_filled(shape: &Shape) -> bool {
    !matches!(shape.kind, ShapeKind::Text | ShapeKind::Drawing | ShapeKind::Tech) && !holds(shape)
}

/// A figure of a flow, which is usually joined and has words.
fn is_step(shape: &Shape) -> bool {
    let is_figure = ShapeKind::FIGURES.contains(&shape.kind) && shape.kind != ShapeKind::Text;
    is_figure && !shape.is_private && shape.picture.is_none() && shape.drawing.is_none()
}

/// How tall a class has to be, that knows it by itself.
#[must_use]
pub fn sections_height(shape: &Shape) -> Option<f32> {
    shape.kind.has_sections().then(|| Sections::height(&shape.text))
}
