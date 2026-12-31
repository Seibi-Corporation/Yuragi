use egui::{Response, Role, ScrollArea, Sense, Ui, WidgetInfo, vec2};

use super::super::super::data::models::ShapeKind;
use super::super::state::EditorState;
use super::editor_names::kind_name;
use super::shape_painter::ShapePainter;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiSwatch,
    YuragiTheme, YuragiTypography,
};
use crate::core::widgets::{YuragiFocusRing, YuragiText};

/// The shapes that can be added: with a click, or dragged to a place.
pub struct ShapesPanel;

impl ShapesPanel {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        YuragiText::new(texts.editor_shapes, YuragiTypography::LABEL).show(ui);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(YuragiSpacing::GAP_4);
            for kind in ShapeKind::ALL {
                let response = tile(ui, kind, kind_name(kind, texts));
                if response.clicked() {
                    state.add_shape(kind, state.camera.center());
                }
                if response.drag_started() {
                    state.start_new(kind);
                }
                if response.drag_stopped() {
                    let place = ui.ctx().pointer_latest_pos();
                    match place.filter(|place| state.camera.view().contains(*place)) {
                        Some(place) => state.finish_gesture(state.camera.to_diagram(place), None),
                        None => state.cancel_gesture(),
                    }
                }
            }
            ui.add_space(YuragiSpacing::GAP_4);
        });
    }
}

fn tile(ui: &mut Ui, kind: ShapeKind, name: &str) -> Response {
    let colors = YuragiColors::of(ui.ctx());
    // Room for the focus ring, which the edge of the scroll would cut.
    let inset = YuragiSpacing::GAP_4;
    let size = vec2(ui.available_width() - 2.0 * inset, YuragiSizes::SHAPE_TILE);
    let place = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(inset);
        ui.allocate_exact_size(size, Sense::click_and_drag())
    });
    let (rect, response) = place.inner;
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), name));

    let fill = if response.is_pointer_button_down_on() {
        colors.pressed
    } else if response.hovered() {
        colors.hover
    } else {
        colors.surface
    };
    ui.painter().rect_filled(rect, YuragiRadius::CONTROL, fill);
    let galley =
        ui.painter().layout_no_wrap(name.to_owned(), YuragiTypography::CAPTION.font(), colors.text);
    let text = rect.center_bottom() - vec2(galley.size().x / 2.0, galley.size().y + inset);
    let middle = egui::pos2(rect.center().x, f32::midpoint(rect.top(), text.y));
    let sample = egui::Rect::from_center_size(middle, YuragiSizes::SHAPE_SAMPLE.into());
    if kind == ShapeKind::Text {
        let font = YuragiTypography::TITLE_2.font();
        let letter = name.chars().next().unwrap_or_default();
        ui.painter().text(middle, egui::Align2::CENTER_CENTER, letter, font, colors.text);
    } else {
        let paper = YuragiSwatch::Paper.colors(YuragiTheme::current(ui.ctx()));
        let zoom = sample.width() / YuragiCanvas::SHAPE[0];
        ShapePainter::paint(ui.painter(), kind, sample, paper, YuragiCanvas::OUTLINE, zoom);
    }
    ui.painter().galley(text, galley, colors.text);
    YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
    response
}
