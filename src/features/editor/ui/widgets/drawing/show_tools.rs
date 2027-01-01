//! What who presents points at, and what they draw over the diagram.

use egui::{
    Color32, CursorIcon, Id, LayerId, Order, Painter, PointerButton, Pos2, Sense, Shape, Stroke, Ui,
};

use super::super::super::state::{EditorState, ShowTool};
use super::subtitles::Subtitles;
use crate::core::theme::{YuragiCanvas, YuragiColors, YuragiMotion, YuragiTheme};

pub struct ShowTools;

impl ShowTools {
    /// Over the parts of the diagram: while something is drawn, they rest.
    pub fn answer(ui: &Ui, state: &mut EditorState) {
        let view = state.camera.view();
        let now = ui.input(|input| input.time);
        match state.ink.tool {
            ShowTool::Hand => {}
            ShowTool::Light => {
                let hover = ui.input(|input| input.pointer.hover_pos());
                if let Some(place) = hover.filter(|place| view.contains(*place)) {
                    ui.set_cursor_icon(CursorIcon::None);
                    state.ink.trail.push((place, now));
                }
                let least = now - YuragiMotion::LIGHT_TRAIL;
                let is_last = state.ink.trail.len() == 1;
                state.ink.trail.retain(|(_, when)| *when > least || is_last);
                if !state.ink.trail.is_empty() {
                    ui.ctx().request_repaint();
                }
            }
            ShowTool::Pencil => {
                let sense = Sense::click_and_drag() - Sense::FOCUSABLE;
                let sheet = ui.interact(view, Id::unique("yuragi_show_pencil"), sense);
                if sheet.hovered() {
                    ui.set_cursor_icon(CursorIcon::Crosshair);
                }
                let is_down = sheet.is_pointer_button_down_on()
                    && ui.input(|input| input.pointer.button_down(PointerButton::Primary));
                if let Some(place) = sheet.interact_pointer_pos().filter(|_| is_down) {
                    let near = YuragiCanvas::PENCIL / state.camera.zoom();
                    state.ink.draw(state.camera.to_diagram(place), near);
                } else {
                    state.ink.lift();
                }
            }
        }
    }

    /// What was drawn, what is read and the light, only while it is presented.
    pub fn paint(ui: &Ui, state: &EditorState) {
        if state.show().is_none() {
            return;
        }
        let painter = ui.painter().with_clip_rect(state.camera.view());
        for line in state.ink.lines() {
            let points: Vec<_> = line.iter().map(|at| state.camera.to_screen(*at)).collect();
            stroke(&painter, &points, YuragiCanvas::PENCIL);
        }
        let film = state.diagram().film();
        Subtitles::paint(ui.painter(), film, state.reel.time, state.camera.view());
        if state.ink.tool == ShowTool::Light {
            let layer = LayerId::new(Order::Foreground, Id::unique("yuragi_show_light"));
            light(&ui.ctx().layer_painter(layer), &state.ink.trail);
        }
    }
}

/// A line with a pale edge, that is seen over any color.
fn stroke(painter: &Painter, points: &[Pos2], wide: f32) {
    let [color, edge] = inks();
    let edges = [(wide * 2.0, edge), (wide, color)];
    for (wide, color) in edges {
        for end in [points.first(), points.last()].into_iter().flatten() {
            painter.circle_filled(*end, wide / 2.0, color);
        }
        painter.add(Shape::line(points.to_vec(), Stroke::new(wide, color)));
    }
}

/// The same in every theme: it goes over any drawing.
fn inks() -> [Color32; 2] {
    let colors = YuragiColors::for_theme(YuragiTheme::Light);
    [colors.accent.rest, colors.accent.text]
}

/// The last place is the brightest, and the ones of before go out.
fn light(painter: &Painter, trail: &[(Pos2, f64)]) {
    let Some((place, now)) = trail.last().copied() else { return };
    let [color, edge] = inks();
    for pair in trail.windows(2) {
        let age = ((now - pair[1].1) / YuragiMotion::LIGHT_TRAIL).clamp(0.0, 1.0) as f32;
        let wide = YuragiCanvas::LIGHT * (1.0 - age);
        let line = Stroke::new(wide, color.gamma_multiply((1.0 - age) / 2.0));
        painter.line_segment([pair[0].0, pair[1].0], line);
    }
    painter.circle_filled(place, YuragiCanvas::LIGHT, color.gamma_multiply(0.5 * 0.5));
    painter.circle_filled(place, YuragiCanvas::LIGHT / 2.0, color);
    let edge = Stroke::new(1.0, edge);
    painter.circle_stroke(place, YuragiCanvas::LIGHT / 2.0, edge);
}
