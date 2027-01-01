use egui::Ui;

use super::super::super::super::data::models::{Fade, Paint};
use super::super::super::state::{EditorState, Turning};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTheme, YuragiTypography};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiColorField, YuragiColorWords,
    YuragiFold, YuragiIconButton, YuragiNumberField, YuragiSelect, YuragiText,
};

/// Any color for the inside and the line of a figure, ways to turn it, and its
/// code.
pub struct PaintFields;

/// What is inside of a figure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Inside {
    Nothing,
    Color,
    Fade,
    Round,
}

impl PaintFields {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        if !state.can_paint() {
            return;
        }
        let theme = state.diagram().background.color.theme(YuragiTheme::current(ui.ctx()));
        let Some((paint, is_own)) = state.paint_seen(theme) else { return };
        ui.add_space(YuragiSpacing::GAP_8);
        // What already has its own colors shows them.
        let is_open = state.shows_paints || is_own;
        let fold = YuragiFold::new(texts.svg_colors, is_open).show(ui);
        if fold.clicked() && !is_own {
            state.shows_paints = !state.shows_paints;
        }
        if !is_open {
            return;
        }
        ui.add_space(YuragiSpacing::GAP_4);
        let mut new = paint;
        let is_done = inside(ui, texts, &mut new) | line(ui, texts, &mut new);
        if new != paint {
            state.repaint(theme, |each| change(each, paint, new));
        }
        if is_done {
            state.close_step();
        }
        ui.add_space(YuragiSpacing::GAP_8);
        YuragiText::new(texts.svg_turn, YuragiTypography::LABEL).show(ui);
        ui.horizontal(|ui| {
            for turning in Turning::ALL {
                let (icon, label) = match turning {
                    Turning::Across => (YuragiIcons::ACROSS, texts.svg_across),
                    Turning::Down => (YuragiIcons::DOWN, texts.svg_down),
                    Turning::Right => (YuragiIcons::TURN, texts.svg_right),
                };
                if YuragiIconButton::new(icon, label).outlined().show(ui).clicked() {
                    state.turn(turning);
                }
            }
        });
        ui.add_space(YuragiSpacing::GAP_8);
        let code = YuragiButton::new(texts.svg_see, YuragiButtonVariant::Secondary);
        if code.icon(YuragiIcons::SVG).show(ui).clicked() {
            state.open_svg(theme, texts.svg_example);
        }
    }
}

/// Only what the person changed goes to the other figures.
fn change(each: &mut Paint, was: Paint, new: Paint) {
    each.follows_palette = false;
    if was.fill != new.fill {
        each.fill = new.fill;
    }
    if was.fade != new.fade {
        each.fade = new.fade;
    }
    if was.line != new.line {
        each.line = new.line;
    }
    if (was.width - new.width).abs() > f32::EPSILON {
        each.width = new.width;
    }
}

fn inside(ui: &mut Ui, texts: &YuragiTexts, paint: &mut Paint) -> bool {
    let now = match (paint.fill, paint.fade) {
        (None, _) => Inside::Nothing,
        (Some(_), None) => Inside::Color,
        (Some(_), Some(fade)) if fade.round.is_some() => Inside::Round,
        (Some(_), Some(_)) => Inside::Fade,
    };
    let choices = [
        YuragiChoice { value: Inside::Nothing, label: texts.svg_nothing },
        YuragiChoice { value: Inside::Color, label: texts.svg_one_color },
        YuragiChoice { value: Inside::Fade, label: texts.svg_fade },
        YuragiChoice { value: Inside::Round, label: texts.svg_fade_round },
    ];
    let mut is_done = false;
    if let Some(chosen) = YuragiSelect::new(texts.svg_inside, &choices).show(ui, now) {
        let color = paint.fill.or(paint.line).unwrap_or([0, 0, 0, u8::MAX]);
        // To its line, which goes well with it.
        let other = paint.line.unwrap_or([u8::MAX; 4]);
        (paint.fill, paint.fade) = match chosen {
            Inside::Nothing => (None, None),
            Inside::Color => (Some(color), None),
            Inside::Fade | Inside::Round => {
                let old = paint.fade;
                let to = old.map_or(other, |fade| fade.to);
                let degrees = old.map_or(YuragiSizes::FADE_DOWN, |fade| fade.degrees);
                let round = (chosen == Inside::Round).then_some([0.5; 2]);
                (Some(color), Some(Fade { to, degrees, round }))
            }
        };
        is_done = true;
    }
    if let Some(fill) = &mut paint.fill {
        let label = if paint.fade.is_some() { texts.svg_from } else { texts.svg_color };
        YuragiColorField::new(label, words(texts)).show(ui, fill);
    }
    if let Some(fade) = &mut paint.fade {
        YuragiColorField::new(texts.svg_to, words(texts)).show(ui, &mut fade.to);
        // A round one goes to all the sides.
        if fade.round.is_none() {
            let width = ui.available_width();
            let way = YuragiNumberField::new(texts.svg_way, width).least(-YuragiSizes::FADE_TURN);
            let way = way.most(YuragiSizes::FADE_TURN);
            let way = way.show(ui, &mut fade.degrees);
            is_done |= way.drag_stopped() || way.lost_focus();
        }
    }
    is_done
}

fn line(ui: &mut Ui, texts: &YuragiTexts, paint: &mut Paint) -> bool {
    ui.add_space(YuragiSpacing::GAP_4);
    let has_line = paint.line.is_some() && paint.width > 0.0;
    let choices = [
        YuragiChoice { value: false, label: texts.svg_nothing },
        YuragiChoice { value: true, label: texts.svg_one_color },
    ];
    let mut is_done = false;
    if let Some(chosen) = YuragiSelect::new(texts.svg_line, &choices).show(ui, has_line) {
        paint.line = chosen.then(|| paint.fill.unwrap_or([0, 0, 0, u8::MAX]));
        paint.width = if paint.width > 0.0 { paint.width } else { 2.0 };
        is_done = true;
    }
    if paint.width <= 0.0 {
        return is_done;
    }
    if let Some(line) = &mut paint.line {
        YuragiColorField::new(texts.svg_line_color, words(texts)).show(ui, line);
        let width = ui.available_width();
        let field = YuragiNumberField::new(texts.svg_line_width, width).least(0.5).decimals(1);
        let field = field.show(ui, &mut paint.width);
        is_done |= field.drag_stopped() || field.lost_focus();
    }
    is_done
}

const fn words<'a>(texts: &YuragiTexts) -> YuragiColorWords<'a> {
    YuragiColorWords {
        hue: texts.svg_hue,
        saturation: texts.svg_saturation,
        light: texts.svg_light,
        solid: texts.svg_solid,
        code: texts.svg_code,
    }
}
