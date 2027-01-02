use egui::text::{LayoutJob, TextWrapping};
use egui::{Frame, Rect, Role, ScrollArea, Sense, Ui, Vec2, WidgetInfo, vec2};

use super::super::super::super::data::models::Diagram;
use super::super::super::state::EditorState;
use super::super::drawing::canvas_overlay::picture;
use super::super::names::editor_names::{shape_name, short_name};
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{YuragiFade, YuragiFocusRing, YuragiText};
use crate::core::widgets::{YuragiScroll, YuragiScrollEdge};

/// The parts of the widget that is on the table, to choose them by their name.
pub struct PartsPanel;

impl PartsPanel {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
        let scroll = ScrollArea::vertical().id_salt("parts").auto_shrink(false);
        YuragiScroll::show_to(YuragiScrollEdge::Bottom, scroll, ui.available_height(), ui, |ui| {
            inset.show(ui, |ui| content(ui, texts, state))
        });
    }
}

fn content(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    let muted = YuragiColors::of(ui.ctx()).muted;
    YuragiText::new(texts.editor_parts, YuragiTypography::TITLE_3).show(ui);
    let is_empty = state.diagram().shapes().is_empty();
    let hint = if is_empty { texts.editor_parts_empty } else { texts.editor_parts_hint };
    YuragiText::new(hint, YuragiTypography::CAPTION).color(muted).show(ui);
    ui.add_space(YuragiSpacing::GAP_4);
    ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
    let shapes = state.diagram().shapes().to_vec();
    let mut chosen = None;
    for shape in shapes.iter().rev() {
        let colors = YuragiColors::of(ui.ctx());
        let size = vec2(ui.available_width(), YuragiSizes::CONTROL);
        let (place, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, shape_name(shape, texts)));
        let fill = YuragiFade::color(&response, colors.surface, colors.hover, colors.pressed);
        ui.painter().rect_filled(place, YuragiRadius::CONTROL, fill);
        let sample = Rect::from_min_size(place.min, Vec2::splat(place.height()));
        let mut alone = Diagram::default();
        alone.copy_of(shape);
        let sample = sample.shrink(YuragiSpacing::GAP_8);
        picture(ui.painter(), &alone, sample, YuragiTheme::current(ui.ctx()));
        let font = YuragiTypography::BODY.font();
        let mut words = LayoutJob::simple_singleline(short_name(shape, texts), font, colors.text);
        let left = sample.right() + YuragiSpacing::GAP_12;
        words.wrap = TextWrapping::truncate_at_width(place.right() - left);
        let words = ui.painter().layout_job(words);
        let corner = egui::pos2(left, place.center().y - words.size().y / 2.0);
        ui.painter().galley(corner, words, colors.text);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
        if response.clicked() {
            chosen = Some(shape.id);
        }
    }
    if let Some(chosen) = chosen {
        state.select([chosen]);
    }
}
