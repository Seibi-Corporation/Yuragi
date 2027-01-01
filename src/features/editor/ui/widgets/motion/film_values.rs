use egui::Ui;

use super::super::super::super::data::models::{FilmPiece, FilmProperty, ObjectId};
use super::super::super::state::{CurveTarget, EditorState, LibraryState};
use super::super::names::editor_names::swatch_name;
use super::animation_fields::AnimationFields;
use super::film_curves::{property_name, swatch_of};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiSpacing, YuragiSwatch, YuragiTypography};
use crate::core::widgets::{YuragiChoice, YuragiNumberField, YuragiSelect, YuragiText};

/// How an object is at the moment that is seen. A change makes a point there.
pub struct FilmValues;

impl FilmValues {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let Some(object) = state.single_shape().map(|shape| shape.id) else { return };
        if !state.reel.is_open || state.diagram().film().track(object).is_none() {
            return;
        }
        YuragiText::new(texts.motion_film_now, YuragiTypography::LABEL).show(ui);
        for pair in [[FilmProperty::X, FilmProperty::Y], [FilmProperty::Size, FilmProperty::Turn]] {
            let width = (ui.available_width() - YuragiSpacing::GAP_8) / 2.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
                for property in pair {
                    number(ui, texts, state, (object, property), width);
                }
            });
        }
        let width = ui.available_width();
        number(ui, texts, state, (object, FilmProperty::Opacity), width);
        color(ui, texts, state, object);
        let muted = YuragiColors::of(ui.ctx()).muted;
        let hint = YuragiText::new(texts.motion_film_now_hint, YuragiTypography::CAPTION);
        hint.color(muted).show(ui);
        ui.add_space(YuragiSpacing::GAP_12);
    }

    /// The curve that brings the value to the selected point.
    pub fn curve(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &LibraryState,
    ) {
        let Some(piece @ FilmPiece::Point(..)) = state.reel.selected else { return };
        let Some((_, point)) = state.selected_point() else { return };
        let mut curve = point.curve;
        if AnimationFields::curve(ui, texts, library.curves(), &mut curve) {
            state.edit_curve(CurveTarget::Film(piece), curve);
        }
        if curve != point.curve {
            state.change_point(piece, |point| point.curve = curve);
        }
    }
}

fn number(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    (object, property): (ObjectId, FilmProperty),
    width: f32,
) {
    // As it is written: what is between two whole numbers is not a change.
    let was = state.film_value(object, property).round();
    let mut value = was;
    let [least, most] = property.limits();
    let field = YuragiNumberField::new(property_name(property, texts), width);
    if field.least(least).most(most).show(ui, &mut value).changed()
        && (value - was).abs() > f32::EPSILON
    {
        let time = state.reel.time;
        state.set_film_value(object, property, time, value);
    }
}

fn color(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, object: ObjectId) {
    let choices =
        YuragiSwatch::ALL.map(|value| YuragiChoice { value, label: swatch_name(value, texts) });
    let now = swatch_of(state.film_value(object, FilmProperty::Color));
    let select = YuragiSelect::new(texts.motion_film_color, &choices);
    if let Some(chosen) = select.show(ui, now) {
        let place = YuragiSwatch::ALL.iter().position(|swatch| *swatch == chosen);
        let value = f32::from(u8::try_from(place.unwrap_or_default()).unwrap_or_default());
        let time = state.reel.time;
        state.set_film_value(object, FilmProperty::Color, time, value);
    }
}
