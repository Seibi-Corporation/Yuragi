use egui::{Rect, Response, Role, Sense, Ui, Vec2, WidgetInfo};

use super::super::super::super::data::models::Connector;
use super::super::super::super::data::services::{ConnectorRoute, Lanes};
use super::super::super::state::EditorState;
use super::super::names::editor_names::connector_name;
use super::super::painters::connector_painter::{ConnectorPainter, line_color};
use super::super::painters::fork_painter::ForkPainter;
use super::canvas::{object_id, open_menu};
use super::in_view::InView;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiCanvas, YuragiColors, YuragiTheme};

/// Draws the connectors and selects the one that is pressed. Returns the one
/// with the keyboard.
pub fn show(ui: &Ui, texts: &YuragiTexts, state: &mut EditorState) -> Option<Response> {
    let mut focused = None;
    let (colors, theme) = (YuragiColors::of(ui.ctx()), YuragiTheme::current(ui.ctx()));
    let diagram = state.diagram();
    let place = |one: &Connector| {
        let ends = (diagram.shape(one.from)?, diagram.shape(one.to)?);
        Some(ends.0.frame.union(ends.1.frame))
    };
    let in_view = InView::of(ui, &state.camera);
    let connectors = in_view.pick(diagram.connectors(), |one| one.id, place);
    let mut forks = ForkPainter::default();
    let lanes = Lanes::of(state.scene(), |shape| state.stage.seen(shape));
    for one in connectors {
        let ends = (state.scene().shape(one.from), state.scene().shape(one.to));
        let (Some(from), Some(to)) = ends else { continue };
        let route = lanes.route(&one, (from, state.stage.seen(from)), (to, state.stage.seen(to)));
        let seen = state.stage.line_part(&one, from, to);
        let Some(middle) = ConnectorRoute::middle(&route) else { continue };
        if state.is_away(one.from) || state.is_away(one.to) {
            continue;
        }

        // Each stretch answers to the pointer; the middle, also to the keyboard.
        let id = object_id(one.id);
        let sense = Sense::click() - Sense::FOCUSABLE;
        let (mut pressed, mut asked) = (false, false);
        let mut hovered = false;
        // From far away the lines are too thin to press; the middle still works.
        let is_near = state.camera.zoom() >= YuragiCanvas::FAR;
        for (index, pair) in route.windows(2).enumerate().filter(|_| is_near) {
            let stretch = Rect::from_two_pos(pair[0], pair[1]);
            let area = state.camera.rect_to_screen(stretch).expand(YuragiCanvas::EDGE_HIT / 2.0);
            let response = ui.interact(area, id.with(index), sense);
            pressed |= response.clicked();
            asked |= response.secondary_clicked();
            hovered |= response.hovered();
        }
        let size = Vec2::splat(YuragiCanvas::HANDLE_HIT);
        let handle = Rect::from_center_size(state.camera.to_screen(middle), size);
        let response = ui.interact(handle, id, Sense::click());
        response.widget_info(|| {
            let is_selected = state.selection().contains(one.id);
            let name = connector_name(&one, state.diagram(), texts);
            WidgetInfo::selected(Role::Button, true, is_selected, name)
        });
        if response.gained_focus() {
            state.camera.glide(|camera| camera.reveal(Rect::from_pos(middle)));
        }
        if asked || response.secondary_clicked() {
            state.select([one.id]);
            open_menu(ui, state, true);
        }
        if pressed || response.clicked() {
            if ui.input(|input| input.modifiers.shift) {
                state.toggle_selected(one.id);
            } else {
                state.select([one.id]);
            }
        }
        let is_marked = hovered || response.hovered() || state.selection().contains(one.id);
        let color = if is_marked { colors.selection } else { line_color(&one, theme) };
        // A line is seen as much as its two ends.
        let color = color.gamma_multiply(seen);
        let painter = ConnectorPainter { painter: ui.painter(), camera: &state.camera, color };
        let drawn = state.stage.drawn(one.id);
        painter.show_drawn(&one, &route, drawn);
        if drawn >= 1.0 {
            forks.add(&one, &route, color);
        }
        if response.has_focus() {
            focused = Some(response);
        }
    }
    forks.paint(ui.painter(), &state.camera);
    focused
}
