use egui::{Rect, Ui, vec2};

use super::super::super::super::data::models::{Shape, ShapeKind};
use super::super::super::state::EditorState;
use super::super::names::editor_names::kind_name;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiCanvas, YuragiSpacing};
use crate::core::widgets::{YuragiChoice, YuragiNumberField, YuragiSelect};

/// Where a shape is, how large, and how it is cut.
pub struct PlaceFields;

impl PlaceFields {
    pub fn frame(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let width = (ui.available_width() - YuragiSpacing::GAP_8) / 2.0;
        let mut corner = shape.frame.min;
        let mut size = shape.frame.size();
        let least = YuragiCanvas::SHAPE_MIN;
        let mut is_done = false;
        let mut row =
            |ui: &mut Ui, first: YuragiNumberField<'_>, a, second: YuragiNumberField<'_>, b| {
                ui.horizontal(|ui| {
                    for response in [first.show(ui, a), second.show(ui, b)] {
                        is_done |= response.drag_stopped() || response.lost_focus();
                    }
                });
            };
        let field = |label| YuragiNumberField::new(label, width);
        row(
            ui,
            field(texts.editor_position_x),
            &mut corner.x,
            field(texts.editor_position_y),
            &mut corner.y,
        );
        row(
            ui,
            field(texts.editor_width).least(least),
            &mut size.x,
            field(texts.editor_height).least(least),
            &mut size.y,
        );
        let changed = Rect::from_min_size(corner, vec2(size.x, size.y));
        if changed != shape.frame {
            state.set_frame(shape.id, changed);
        }
        if is_done {
            state.close_step();
        }
    }

    pub fn level(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        if !shape.kind.is_part() || shape.kind == ShapeKind::Button {
            return;
        }
        let mut level = shape.level;
        let width = ui.available_width();
        let field = YuragiNumberField::new(texts.editor_level, width);
        let field = field.least(0.0).most(Shape::FULL).show(ui, &mut level);
        if (level - shape.level).abs() > f32::EPSILON {
            state.set_level(shape.id, level);
        }
        if field.drag_stopped() || field.lost_focus() {
            state.close_step();
        }
    }

    /// The figure that cuts a photo.
    pub fn cut(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        if shape.picture.is_none() {
            return;
        }
        let name = |kind| {
            if kind == ShapeKind::Picture { texts.editor_rounded } else { kind_name(kind, texts) }
        };
        let choices = ShapeKind::CUTS.map(|kind| YuragiChoice { value: kind, label: name(kind) });
        if let Some(kind) = YuragiSelect::new(texts.editor_cut, &choices).show(ui, shape.kind) {
            state.set_cut(shape.id, kind);
        }
    }
}
