use egui::{Frame, Key, Rect, ScrollArea, Ui, vec2};

use super::super::super::data::models::{Shape, ShapeKind};
use super::super::state::{EditorState, LibraryState};
use super::align_fields::AlignFields;
use super::animation_fields::AnimationFields;
use super::arrange_fields::ArrangeFields;
use super::chip_fields::ChipFields;
use super::connector_fields::ConnectorFields;
use super::cube_fields::CubeFields;
use super::editor_names::{figure_name, kind_name, swatch_name};
use super::figure_fields::FigureFields;
use super::film_fields::FilmFields;
use super::paint_fields::PaintFields;
use super::pin_fields::PinFields;
use super::state_fields::StateFields;
use super::story_fields::StoryFields;
use super::tech_fields::TechFields;
use super::texture_fields::TextureFields;
use super::widget_fields::WidgetFields;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiIcons, YuragiSpacing, YuragiSwatch, YuragiTheme,
    YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiNumberField, YuragiSelect,
    YuragiSwatchChoice, YuragiSwatchPicker, YuragiText, YuragiTextField,
};

/// What can be changed in the selection.
pub struct Inspector;

impl Inspector {
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        state: &mut EditorState,
        library: &mut LibraryState,
    ) {
        // Room for the focus ring, which the edge of the scroll would cut.
        let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
        let content = |ui: &mut Ui| {
            let single = state.single_shape().cloned();
            let count = state.selection().ids().len();
            let title = match &single {
                Some(shape) => figure_name(shape, texts).to_owned(),
                None if count == 1 => texts.editor_connector.to_owned(),
                None => texts.editor_selected(&count.to_string()),
            };
            YuragiText::new(&title, YuragiTypography::TITLE_3).show(ui);
            ui.add_space(YuragiSpacing::GAP_8);
            if state.selected_shapes().next().is_some() && lock(ui, texts, state) {
                return;
            }
            // What is changed is of a state, so it is said before anything else.
            let has_states = state.diagram().states(&state.selected_widget()).len() > 1;
            if has_states {
                StateFields::show(ui, texts, state);
                ui.add_space(YuragiSpacing::GAP_16);
            }
            FilmFields::show(ui, texts, state, library);
            if let Some(one) = state.single_connector().cloned() {
                ConnectorFields::show(ui, texts, state, &one);
                AlignFields::look(ui, texts, state);
            }
            if let Some(shape) = &single {
                // The blocks are in their cell, always with the same size.
                if shape.cube.is_none() {
                    frame(ui, texts, state, shape);
                }
                level(ui, texts, state, shape);
                cut(ui, texts, state, shape);
                FigureFields::points(ui, texts, state, shape);
                ChipFields::show(ui, texts, state, shape);
                CubeFields::show(ui, texts, state, shape);
                StoryFields::show(ui, texts, state, shape);
                TechFields::show(ui, texts, state, library, shape);
                ui.add_space(YuragiSpacing::GAP_12);
            }
            if state.selected_shapes().next().is_some() {
                WidgetFields::asked(ui, texts, state);
                // The blocks bring their own look, and a photo alone has
                // nothing to paint.
                let has_look = |shape: &Shape| shape.cube.is_none();
                let is_plain = state.selected_shapes().any(has_look);
                let is_photo = |shape: &Shape| shape.kind == ShapeKind::Picture;
                if state.selected_shapes().any(|shape| has_look(shape) && !is_photo(shape)) {
                    swatches(ui, texts, state);
                    PaintFields::show(ui, texts, state);
                }
                if is_plain && single.as_ref().is_none_or(|shape| shape.story.is_none()) {
                    TextureFields::show(ui, texts, state);
                }
                AlignFields::look(ui, texts, state);
                FigureFields::combine(ui, texts, state);
                groups(ui, texts, state);
                if is_plain && state.selected_shapes().nth(1).is_some() {
                    ui.add_space(YuragiSpacing::GAP_16);
                    AlignFields::show(ui, texts, state);
                    ArrangeFields::show(ui, texts, state);
                }
                ChipFields::part(ui, texts, state);
                if !has_states {
                    ui.add_space(YuragiSpacing::GAP_12);
                    StateFields::show(ui, texts, state);
                }
                ui.add_space(YuragiSpacing::GAP_16);
                WidgetFields::parade(ui, texts, state, library);
                ui.add_space(YuragiSpacing::GAP_12);
                widget(ui, texts, state, library);
            }
            if let Some(shape) = &single {
                ui.add_space(YuragiSpacing::GAP_16);
                WidgetFields::part(ui, texts, state, shape);
                ui.add_space(YuragiSpacing::GAP_16);
                if shape.chip.is_none() && shape.cube.is_none() && shape.story.is_none() {
                    PinFields::show(ui, texts, state, shape);
                    ui.add_space(YuragiSpacing::GAP_16);
                }
                AnimationFields::entrance(ui, texts, state, library, shape);
                ui.add_space(YuragiSpacing::GAP_16);
                actions(ui, texts, state, shape);
                ui.add_space(YuragiSpacing::GAP_16);
                let muted = YuragiColors::of(ui.ctx()).muted;
                let sections = shape.kind.has_sections().then_some(texts.uml_sections_hint);
                let hints = [texts.editor_write_hint, texts.editor_connect_hint];
                for hint in sections.into_iter().chain(hints) {
                    YuragiText::new(hint, YuragiTypography::CAPTION).color(muted).show(ui);
                }
            }
            ui.add_space(YuragiSpacing::GAP_8);
        };
        let scroll = ScrollArea::vertical().auto_shrink(false);
        scroll.show(ui, |ui| inset.show(ui, content));
    }
}

/// Locks the selection or lets it go. Says if there is nothing else to change.
fn lock(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) -> bool {
    let is_locked = state.has_locked();
    let (icon, label) = if is_locked {
        (YuragiIcons::LOCK, texts.layers_let_go_it)
    } else {
        (YuragiIcons::LOCK_OPEN, texts.layers_lock_it)
    };
    let button = YuragiButton::new(label, YuragiButtonVariant::Secondary).icon(icon);
    if button.show(ui).clicked() {
        state.turn_lock();
    }
    let is_all = state.selected_shapes().all(|shape| shape.is_locked);
    if is_all {
        let muted = YuragiColors::of(ui.ctx()).muted;
        let hint = YuragiText::new(texts.layers_locked_hint, YuragiTypography::CAPTION);
        hint.color(muted).show(ui);
    }
    ui.add_space(YuragiSpacing::GAP_8);
    is_all
}

/// What it does is told in the panel of the blocks.
fn actions(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
    YuragiText::new(texts.editor_actions, YuragiTypography::LABEL).show(ui);
    let muted = YuragiColors::of(ui.ctx()).muted;
    let hint = YuragiText::new(texts.editor_actions_hint, YuragiTypography::CAPTION);
    hint.color(muted).show(ui);
    let count = state.diagram().scripts_of(shape.id).count().to_string();
    let label = texts.blocks_open(&count);
    let open = YuragiButton::new(&label, YuragiButtonVariant::Secondary);
    if open.show(ui).clicked() {
        state.toggle_blocks();
    }
}

fn frame(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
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

fn level(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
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
fn cut(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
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

fn swatches(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    // As they look on the canvas, which can be dark in a light app.
    let theme = state.diagram().background.color.theme(YuragiTheme::current(ui.ctx()));
    let choices = YuragiSwatch::ALL.map(|value| YuragiSwatchChoice {
        value,
        label: swatch_name(value, texts),
        colors: value.colors(theme),
    });
    // The colors that an SVG brought are not one of these.
    let own = |shape: &Shape| {
        let paint = shape.drawing.as_ref().and_then(|one| one.paint());
        paint.is_some_and(|paint| !paint.follows_palette)
    };
    let used: Vec<_> =
        state.selected_shapes().map(|shape| (!own(shape)).then_some(shape.swatch)).collect();
    let first = used.first().copied();
    let chosen = first.filter(|first| used.iter().all(|other| other == first)).flatten();
    if let Some(swatch) = YuragiSwatchPicker::new(texts.editor_color, &choices).show(ui, chosen) {
        state.set_swatch(swatch);
    }
}

fn groups(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let button = |label| YuragiButton::new(label, YuragiButtonVariant::Secondary);
    if state.can_group() && button(texts.editor_group).show(ui).clicked() {
        state.group_selection();
    }
    if state.can_ungroup() && button(texts.editor_ungroup).show(ui).clicked() {
        state.ungroup_selection();
    }
}

/// Keeps the selection to use it again. The name starts as its first words.
fn widget(ui: &mut Ui, texts: &YuragiTexts, state: &EditorState, library: &mut LibraryState) {
    let things = state.selected_shapes().filter_map(|one| one.tech.as_ref());
    let words = things.map(|tech| tech.name.as_str());
    let words = words.chain(state.selected_shapes().map(|one| one.text.as_str()));
    let first = words.into_iter().find(|text| !text.is_empty());
    let kind = state.selected_shapes().next().map(|shape| figure_name(shape, texts));
    let proposed = first.or(kind).unwrap_or_default();
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.editor_widget_hint, YuragiTypography::CAPTION).color(muted).show(ui);
    let name = library.draft_name(state.selection().ids(), proposed);
    let field = YuragiTextField::new(texts.editor_widget_name).show(ui, name);
    let by_enter = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
    let name = name.clone();
    let save = YuragiButton::new(texts.editor_widget_save, YuragiButtonVariant::Primary)
        .enabled(!name.trim().is_empty())
        .show(ui);
    if save.clicked() || by_enter {
        library.add(&name, state.selection_content());
    }
}
