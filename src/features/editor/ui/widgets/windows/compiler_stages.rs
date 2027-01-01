use egui::{Align, Align2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use super::super::super::super::data::models::Diagram;
use super::super::super::super::data::services::{Word, WordKind};
use super::super::super::state::{CompileStep, Compiling};
use super::super::drawing::canvas_overlay::picture_with_words;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiCanvas, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiSwatch, YuragiSwatchColors, YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{YuragiChoice, YuragiChoiceGroup, YuragiText, YuragiView};

/// What the compiler does with a program, one step at a time.
pub fn seeing(ui: &mut Ui, texts: &YuragiTexts, open: &mut Compiling, height: f32) {
    let steps = CompileStep::ALL.map(|value| {
        let label = match value {
            CompileStep::Words => texts.compiler_words,
            CompileStep::Tree => texts.compiler_tree,
            CompileStep::Orders => texts.compiler_orders,
        };
        YuragiChoice { value, label }
    });
    if let Some(step) = YuragiChoiceGroup::new(texts.compiler_see, &steps).show(ui, open.step) {
        (open.step, open.is_first) = (step, true);
    }
    ui.add_space(YuragiSpacing::GAP_4);
    let count = match open.step {
        CompileStep::Words => open.done().words.iter().filter(|word| !is_end(word)).count(),
        CompileStep::Tree => open.tree().shapes().len(),
        CompileStep::Orders => open.done().orders.len(),
    };
    let count = count.to_string();
    let (name, about) = match open.step {
        CompileStep::Words => ("compiler_words", texts.compiler_words_count(&count)),
        CompileStep::Tree => ("compiler_tree", texts.compiler_tree_count(&count)),
        CompileStep::Orders => ("compiler_orders", texts.compiler_orders_count(&count)),
    };
    let is_first = std::mem::take(&mut open.is_first);
    let size = vec2(ui.available_width(), height - YuragiSizes::CONTROL);
    YuragiView::new(name, &about).show(ui, size, |ui| {
        if open.problem().is_some() {
            // The last one that was right, while this one is half written.
            ui.multiply_opacity(YuragiCanvas::STALE);
        }
        match open.step {
            CompileStep::Words => words(ui, &open.done().words),
            CompileStep::Tree => tree(ui, open.tree(), is_first),
            CompileStep::Orders => orders(ui, open),
        }
    });
    ui.add_space(YuragiSpacing::GAP_4);
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(&about, YuragiTypography::CAPTION).color(muted).show(ui);
}

fn is_end(word: &Word) -> bool {
    word.kind == WordKind::End
}

/// Each word in its color, and each line of the program in its own.
fn words(ui: &mut Ui, words: &[Word]) {
    let theme = YuragiTheme::current(ui.ctx());
    ui.spacing_mut().item_spacing = Vec2::splat(YuragiSpacing::GAP_4);
    ui.spacing_mut().interact_size.y = 0.0;
    for line in words.split(is_end).filter(|line| !line.is_empty()) {
        ui.horizontal(|ui| {
            for word in line {
                let swatch = match word.kind {
                    WordKind::Number(_) | WordKind::Text(_) => YuragiSwatch::Green,
                    WordKind::Key(_) => YuragiSwatch::Blue,
                    WordKind::Sign(_) => YuragiSwatch::Amber,
                    _ => YuragiSwatch::Paper,
                };
                tag(ui, &word.text, swatch.colors(theme));
            }
        });
    }
}

fn tag(ui: &mut Ui, text: &str, colors: YuragiSwatchColors) {
    let font = YuragiTypography::CAPTION.font();
    let words = ui.painter().layout_no_wrap(text.to_owned(), font, colors.text);
    let margin = vec2(YuragiSpacing::GAP_8, YuragiSpacing::GAP_4);
    let (place, _) = ui.allocate_exact_size(words.size() + margin * 2.0, Sense::hover());
    let line = Stroke::new(YuragiBorders::THIN, colors.outline);
    ui.painter().rect(place, YuragiRadius::CONTROL, colors.fill, line, StrokeKind::Inside);
    ui.painter().galley(place.min + margin, words, colors.text);
}

/// The tree, never so small that its words are not read.
fn tree(ui: &mut Ui, tree: &Diagram, is_first: bool) {
    let Some(bounds) = tree.bounds() else { return };
    let room = ui.available_size();
    let fits = (room / bounds.size()).min_elem().clamp(YuragiSizes::TREE_LEAST, 1.0);
    let size = bounds.size() * fits;
    let place = YuragiView::middle(ui, size);
    ui.allocate_rect(place, Sense::hover());
    if is_first {
        let root = tree.shapes().first().map_or(bounds, |shape| shape.frame);
        let corner = place.min + (root.min - bounds.min) * fits;
        ui.scroll_to_rect(Rect::from_min_size(corner, root.size() * fits), Some(Align::Center));
    }
    picture_with_words(ui.painter(), tree, place, YuragiTheme::current(ui.ctx()));
}

/// The orders, with the line of the program that each one comes from.
fn orders(ui: &mut Ui, open: &Compiling) {
    let colors = YuragiColors::of(ui.ctx());
    let style = YuragiTypography::BODY;
    ui.spacing_mut().item_spacing.y = 0.0;
    for order in &open.done().orders {
        let size = vec2(ui.available_width(), style.line);
        let (row, _) = ui.allocate_exact_size(size, Sense::hover());
        if !ui.is_rect_visible(row) {
            continue;
        }
        let put = |left: f32, text: &str, color| {
            let corner = pos2(row.left() + left, row.top());
            ui.painter().text(corner, Align2::LEFT_TOP, text, style.font(), color);
        };
        put(0.0, &order.line.to_string(), colors.muted);
        // A label is at the edge, and what it does a little inside.
        let is_label = order.text.ends_with(':');
        let (code, about) = order.text.split_once(';').unwrap_or((&order.text, ""));
        let left = YuragiSpacing::GAP_32;
        put(if is_label { left } else { left * 2.0 }, code, colors.text);
        put(YuragiSizes::COMPILER_ABOUT, about, colors.muted);
    }
}
