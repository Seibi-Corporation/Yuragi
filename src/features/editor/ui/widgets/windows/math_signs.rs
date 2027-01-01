//! The buttons that write a part of a formula, each one with its drawing.

use std::sync::OnceLock;

use egui::{Color32, Rect, Stroke, Ui, Vec2};

use super::super::super::super::data::models::Drawing;
use super::super::super::super::data::services::{MATH_EXAMPLES, MATH_SIGNS, Typesetter};
use super::super::painters::drawing_painter::Look;
use super::super::painters::math_painter::MathPainter;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::{YuragiButton, YuragiButtonVariant, YuragiIconButton, YuragiText};

/// The buttons of the signs, and the ones of the examples.
pub struct MathSigns;

impl MathSigns {
    /// Says the part that the person wants.
    pub fn show(ui: &mut Ui, texts: &YuragiTexts) -> Option<&'static str> {
        static DRAWN: OnceLock<Vec<Option<Drawing>>> = OnceLock::new();
        let drawn =
            DRAWN.get_or_init(|| MATH_SIGNS.map(|[_, seen]| Typesetter::set(seen).ok()).into());
        let names = [
            texts.math_fraction,
            texts.math_power,
            texts.math_index,
            texts.math_root,
            texts.math_sum,
            texts.math_integral,
            texts.math_limit,
            texts.math_partial,
            texts.math_matrix,
            texts.math_vector,
            texts.math_greek,
            texts.math_infinity,
            texts.math_color,
            texts.math_words,
        ];
        title(ui, texts.math_signs);
        let mut wanted = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(YuragiSpacing::GAP_8);
            for ((name, [piece, _]), drawing) in names.into_iter().zip(MATH_SIGNS).zip(drawn) {
                let picture = |ui: &Ui, place: Rect| {
                    let Some(drawing) = drawing else { return };
                    // A formula needs more room than an icon.
                    let place = place.expand(YuragiSpacing::GAP_4);
                    sign(ui, drawing, place);
                };
                let button = YuragiIconButton::new(YuragiIcons::FORMULA, name);
                if button.outlined().picture(&picture).show(ui).clicked() {
                    wanted = Some(piece);
                }
            }
        });
        wanted
    }

    /// Whole formulas, to begin with one.
    pub fn examples(ui: &mut Ui, texts: &YuragiTexts) -> Option<&'static str> {
        let names = [
            texts.math_squares,
            texts.math_euler,
            texts.math_gauss,
            texts.math_heat,
            texts.math_turn,
            texts.math_fluids,
        ];
        title(ui, texts.math_examples);
        let mut wanted = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(YuragiSpacing::GAP_8);
            for (name, text) in names.into_iter().zip(MATH_EXAMPLES) {
                if YuragiButton::new(name, YuragiButtonVariant::Secondary).show(ui).clicked() {
                    wanted = Some(text);
                }
            }
        });
        wanted
    }
}

fn title(ui: &mut Ui, words: &str) {
    ui.add_space(YuragiSpacing::GAP_8);
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(words, YuragiTypography::CAPTION).color(muted).show(ui);
    // A letter like j goes down to where the focus ring is.
    ui.add_space(YuragiSpacing::GAP_4);
}

/// As large as it fits, but its letters never larger than an icon.
fn sign(ui: &Ui, drawing: &Drawing, place: Rect) {
    let Some(size) = drawing.math().map(|math| Vec2::from(math.size)) else { return };
    let letter = (place.size() / size).min_elem().min(YuragiSizes::ICON);
    let fill = YuragiColors::of(ui.ctx()).text;
    let look = Look { fill, fade: None, line: Stroke::new(0.0, Color32::TRANSPARENT) };
    let frame = Rect::from_center_size(place.center(), size * letter);
    if let Some(formula) = MathPainter::of(ui.painter(), drawing, frame, look) {
        formula.paint(|at| at);
    }
}
