use egui::Ui;

use super::super::super::data::models::{Animation, Recipe, Shape, StateTag};
use super::super::state::{EditorState, LibraryState, Order};
use super::animation_fields::{AnimationFields, curve_choices};
use super::editor_names::{recipe_name, short_name, state_names, swatch_name};
use super::move_picture::MovePicture;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiColors, YuragiIcons, YuragiMotion, YuragiSpacing, YuragiSwatch, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiNumberField,
    YuragiSelect, YuragiText, YuragiTextField,
};

/// The fields of the parts of a widget: what they are called, their states and
/// how they come in.
pub struct WidgetFields;

impl WidgetFields {
    /// The name of a part, and if who uses the widget is asked for it.
    pub fn part(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let mut name = shape.name.clone();
        if YuragiTextField::new(texts.editor_part_name).show(ui, &mut name).changed() {
            state.set_name(shape.id, &name);
        }
        let choices = [
            YuragiChoice { value: false, label: texts.editor_asks_no },
            YuragiChoice { value: true, label: texts.editor_asks_yes },
        ];
        ui.add_space(YuragiSpacing::GAP_4);
        let group = YuragiChoiceGroup::new(texts.editor_asks, &choices);
        if let Some(is_asked) = group.show(ui, shape.is_asked) {
            state.set_asked(shape.id, is_asked);
        }
    }

    /// The words and the colors that the widget asks for.
    pub fn asked(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let ids = state.selected_widget();
        let shapes = ids.iter().filter_map(|id| state.diagram().shape(*id));
        let asked: Vec<_> = shapes.filter(|shape| shape.is_asked).cloned().collect();
        if asked.is_empty() || ids.len() < 2 {
            return;
        }
        YuragiText::new(texts.editor_asked, YuragiTypography::LABEL).show(ui);
        for shape in asked {
            let name =
                if shape.name.is_empty() { short_name(&shape, texts) } else { shape.name.clone() };
            ui.push_id(shape.id.0, |ui| {
                let mut words = shape.text.clone();
                if YuragiTextField::new(&texts.editor_asked_words(&name))
                    .show(ui, &mut words)
                    .changed()
                {
                    state.set_words(shape.id, &words);
                }
                let colors = YuragiSwatch::ALL
                    .map(|value| YuragiChoice { value, label: swatch_name(value, texts) });
                let label = texts.editor_asked_color(&name);
                let select = YuragiSelect::new(&label, &colors);
                if let Some(swatch) = select.show(ui, shape.swatch) {
                    state.paint(&[shape.id], swatch);
                }
            });
        }
        ui.add_space(YuragiSpacing::GAP_12);
    }

    /// The states of the widget. What is changed belongs to the chosen one.
    pub fn states(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let ids = state.selected_widget();
        let names = state_names(state.diagram(), &ids, texts);
        let now = state.diagram().state_now(&ids);
        let muted = YuragiColors::of(ui.ctx()).muted;
        let choices: Vec<_> =
            names.iter().map(|(value, label)| YuragiChoice { value: *value, label }).collect();
        let group = YuragiChoiceGroup::new(texts.editor_states, &choices);
        if let Some(chosen) = group.show(ui, now.id) {
            state.show_state(chosen);
        }
        let hint = if names.len() > 1 { texts.editor_states_use } else { texts.editor_states_hint };
        YuragiText::new(hint, YuragiTypography::CAPTION).color(muted).show(ui);
        if now.id != 0 {
            let mut name = now.name.clone();
            if YuragiTextField::new(texts.editor_state_name).show(ui, &mut name).changed() {
                state.rename_state(&StateTag { id: now.id, name });
            }
        }
        ui.horizontal_wrapped(|ui| {
            let add = YuragiButton::new(texts.editor_state_add, YuragiButtonVariant::Secondary);
            if add.icon(YuragiIcons::PLUS).show(ui).clicked() {
                let number = names.len();
                state.add_state(&texts.editor_state_new(&number.to_string()));
            }
            if now.id != 0 {
                let remove =
                    YuragiButton::new(texts.editor_state_remove, YuragiButtonVariant::Text);
                if remove.show(ui).clicked() {
                    state.remove_state(now.id);
                }
            }
        });
    }

    /// The parts come in one after another.
    pub fn parade(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &LibraryState,
    ) {
        if state.selected_widget().len() < 2 {
            return;
        }
        YuragiText::new(texts.editor_parade, YuragiTypography::LABEL).show(ui);
        let mut parade = state.parade;
        let recipes =
            Recipe::ALL.map(|value| YuragiChoice { value, label: recipe_name(value, texts) });
        let select =
            YuragiSelect::new(texts.editor_entrance, &recipes).pictures(&MovePicture::recipe);
        if let Some(recipe) = select.show(ui, parade.animation.recipe) {
            parade.animation.recipe = recipe;
        }
        AnimationFields::seconds(ui, texts, &mut parade.animation.seconds);
        let width = ui.available_width();
        YuragiNumberField::new(texts.editor_parade_gap, width)
            .least(0.0)
            .most(YuragiMotion::LONGEST)
            .decimals(2)
            .show(ui, &mut parade.gap);
        let orders = Order::ALL.map(|value| {
            let label = match value {
                Order::AsDrawn => texts.editor_order_drawn,
                Order::Backwards => texts.editor_order_backwards,
                Order::LeftToRight => texts.editor_order_right,
                Order::TopToBottom => texts.editor_order_down,
            };
            YuragiChoice { value, label }
        });
        let select = YuragiSelect::new(texts.editor_order, &orders);
        if let Some(order) = select.show(ui, parade.order) {
            parade.order = order;
        }
        let curves: Vec<_> = curve_choices(texts, library.curves()).collect();
        let select = YuragiSelect::new(texts.editor_curve, &curves);
        if let Some(curve) = select.show(ui, parade.animation.curve) {
            parade.animation.curve = curve;
        }
        state.parade = parade;
        ui.add_space(YuragiSpacing::GAP_4);
        let apply = YuragiButton::new(texts.editor_parade_apply, YuragiButtonVariant::Secondary);
        if apply.icon(YuragiIcons::PLAY).show(ui).clicked() {
            state.parade(parade);
        }
    }

    /// How long an entrance waits.
    pub fn delay(ui: &mut Ui, texts: &YuragiTexts, animation: &mut Animation) {
        let width = ui.available_width();
        YuragiNumberField::new(texts.editor_delay, width)
            .least(0.0)
            .most(Animation::LONGEST)
            .decimals(2)
            .show(ui, &mut animation.delay);
    }
}
