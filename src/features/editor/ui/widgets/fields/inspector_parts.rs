use egui::{Key, Sense, Ui, vec2};

use super::super::super::super::data::models::{InspectorPart, Shape, ShapeKind};
use super::super::super::state::{DeskState, EditorState, LibraryState};
use super::super::motion::animation_fields::AnimationFields;
use super::super::names::editor_names::{figure_name, swatch_name};
use super::align_fields::AlignFields;
use super::arrange_fields::ArrangeFields;
use super::chip_fields::ChipFields;
use super::figure_fields::FigureFields;
use super::link_fields::LinkFields;
use super::paint_fields::PaintFields;
use super::pin_fields::PinFields;
use super::place_fields::PlaceFields;
use super::state_fields::StateFields;
use super::texture_fields::TextureFields;
use super::widget_fields::WidgetFields;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiSpacing, YuragiSwatch, YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiFold, YuragiSwatchChoice, YuragiSwatchPicker,
    YuragiText, YuragiTextField,
};

/// The sections of the panel of the selection, which open and fold.
pub struct InspectorParts<'a> {
    pub texts: &'a YuragiTexts,
    pub state: &'a mut EditorState,
    pub library: &'a mut LibraryState,
    pub desk: &'a mut DeskState,
    /// The figure, when there is only one.
    pub single: Option<&'a Shape>,
}

impl InspectorParts<'_> {
    pub fn show(&mut self, ui: &mut Ui) {
        for part in InspectorPart::ALL {
            // A name with nothing inside would only be a disappointment.
            if part == InspectorPart::Place && !self.has_place() {
                continue;
            }
            self.part(ui, part);
        }
    }

    fn part(&mut self, ui: &mut Ui, part: InspectorPart) {
        ui.add_space(YuragiSpacing::GAP_8);
        let size = vec2(ui.available_width(), YuragiBorders::THIN);
        let (line, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect_filled(line, 0.0, YuragiColors::of(ui.ctx()).divider);
        let texts = self.texts;
        let name = match part {
            InspectorPart::Place => texts.desk_part_place,
            InspectorPart::Look => texts.desk_part_look,
            InspectorPart::Life => texts.desk_part_life,
            InspectorPart::Reuse => texts.desk_part_reuse,
        };
        let is_open = self.desk.is_part_open(part);
        if YuragiFold::new(name, is_open).show(ui).clicked() {
            self.desk.open_part(part, !is_open);
        }
        if !is_open {
            return;
        }
        ui.add_space(YuragiSpacing::GAP_4);
        match part {
            InspectorPart::Place => self.place(ui),
            InspectorPart::Look => self.look(ui),
            InspectorPart::Life => self.life(ui),
            InspectorPart::Reuse => self.reuse(ui),
        }
    }

    /// The blocks are in their cell, always with the same size.
    fn has_place(&self) -> bool {
        self.is_plain() || self.state.can_group() || self.state.can_ungroup()
    }

    fn is_plain(&self) -> bool {
        self.state.selected_shapes().any(|shape| shape.cube.is_none())
    }

    fn place(&mut self, ui: &mut Ui) {
        let (texts, state) = (self.texts, &mut *self.state);
        if let Some(shape) = self.single {
            if shape.cube.is_none() {
                PlaceFields::frame(ui, texts, state, shape);
            }
            PlaceFields::cut(ui, texts, state, shape);
        }
        groups(ui, texts, state);
        if self.single.is_none() && state.selected_shapes().any(|shape| shape.cube.is_none()) {
            AlignFields::show(ui, texts, state);
            ArrangeFields::show(ui, texts, state);
        }
    }

    fn look(&mut self, ui: &mut Ui) {
        let is_plain = self.is_plain();
        let (texts, state) = (self.texts, &mut *self.state);
        // The blocks bring their own look, and a photo alone has nothing to
        // paint.
        let can_paint = |shape: &Shape| shape.cube.is_none() && shape.kind != ShapeKind::Picture;
        if state.selected_shapes().any(can_paint) {
            swatches(ui, texts, state);
            PaintFields::show(ui, texts, state);
        }
        if is_plain && self.single.is_none_or(|shape| shape.story.is_none()) {
            TextureFields::show(ui, texts, state);
        }
        AlignFields::look(ui, texts, state);
        FigureFields::combine(ui, texts, state);
        ui.add_space(YuragiSpacing::GAP_8);
        LinkFields::private(ui, texts, state);
    }

    fn life(&mut self, ui: &mut Ui) {
        let (texts, state) = (self.texts, &mut *self.state);
        if let Some(shape) = self.single {
            AnimationFields::entrance(ui, texts, state, self.library, shape);
            ui.add_space(YuragiSpacing::GAP_16);
        }
        WidgetFields::parade(ui, texts, state, self.library);
        // With several, they are said before anything else.
        if state.diagram().states(&state.selected_widget()).len() == 1 {
            ui.add_space(YuragiSpacing::GAP_12);
            StateFields::show(ui, texts, state);
        }
        let Some(shape) = self.single else { return };
        ui.add_space(YuragiSpacing::GAP_16);
        if shape.chip.is_none() && shape.cube.is_none() && shape.story.is_none() {
            PinFields::show(ui, texts, state, shape);
            ui.add_space(YuragiSpacing::GAP_16);
        }
        LinkFields::show(ui, texts, state, shape);
        LinkFields::web(ui, texts, state, shape);
        actions(ui, texts, state, shape);
    }

    fn reuse(&mut self, ui: &mut Ui) {
        let (texts, state) = (self.texts, &mut *self.state);
        ChipFields::part(ui, texts, state);
        widget(ui, texts, state, self.library);
        if let Some(shape) = self.single {
            WidgetFields::part(ui, texts, state, shape);
        }
    }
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

/// The colors of the palette, as they look on the canvas, which can be dark in a
/// light app.
pub fn swatch_choices<'a>(
    ui: &Ui,
    texts: &'a YuragiTexts,
    state: &EditorState,
) -> [YuragiSwatchChoice<'a, YuragiSwatch>; YuragiSwatch::ALL.len()] {
    let theme = state.diagram().background.theme(YuragiTheme::current(ui.ctx()));
    YuragiSwatch::ALL.map(|value| YuragiSwatchChoice {
        value,
        label: swatch_name(value, texts),
        colors: value.colors(theme),
    })
}

fn swatches(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let choices = swatch_choices(ui, texts, state);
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
