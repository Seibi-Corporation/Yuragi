use egui::{
    Align2, CursorIcon, Id, Key, PointerButton, Pos2, Rect, Response, Sense, Ui, UiBuilder,
};

use super::super::super::super::data::models::ObjectId;
use super::super::super::state::{ContextMenu, EditorState};
use super::super::painters::cube_painter::CubePainter;
use super::super::painters::tech_painter::TechPainter;
use super::super::windows::finder_window::keys_of_finder;
use super::canvas_connectors;
use super::canvas_handles;
use super::canvas_overlay::{beat, change_dress, gesture, guides, new_object, pattern};
use super::canvas_shapes;
use super::canvas_text;
use super::cube_canvas;
use super::pen_canvas;
use super::points_handles;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiCanvas, YuragiColors, YuragiRadius, YuragiSpacing, YuragiTheme, YuragiTypography,
};
use crate::core::widgets::YuragiFocusRing;

/// The canvas: what is drawn, and everything the pointer does on it.
pub struct Canvas;

impl Canvas {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let view = ui.available_rect_before_wrap();
        state.set_view(view);
        state.go_on(ui.ctx());
        state.stage.shows_away = !state.reel.is_playing;
        // The keyboard goes from shape to shape, so the canvas itself is not a
        // stop for the Tab key.
        let sense = Sense::click_and_drag() - Sense::FOCUSABLE;
        // Always the same one: a panel that closes while a frame is dragged does
        // not end the drag.
        ui.advance_cursor_after_rect(view);
        let background = ui.interact(view, Id::unique("yuragi_canvas"), sense);
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(view));
        ui.set_clip_rect(view);
        let ctx = ui.ctx().clone();
        let backdrop = state.diagram().background;
        backdrop.scope(&ctx, || Self::draw(ui, texts, state, &background));
        let color = backdrop.dress.color(backdrop.color, YuragiTheme::current(&ctx));
        change_dress(ui, view, color);
    }

    fn draw(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, background: &Response) {
        let view = state.camera.view();
        let panning = navigate(ui, view, state);
        if background.secondary_clicked() {
            open_menu(ui, state, false);
        }
        let colors = YuragiColors::of(ui.ctx());
        ui.painter().rect_filled(view, 0.0, colors.background);
        pattern(ui.painter(), &state.camera, state.diagram().background.pattern, colors.grid);
        canvas_shapes::lanes(ui, state);
        beat(ui, state);
        let connector = canvas_connectors::show(ui, texts, state);
        CubePainter::look(ui.ctx(), state.scene());
        TechPainter::set_alive(ui.ctx(), false);
        // A brush goes over everything.
        let is_brushing = state.cube_brush().is_some();
        let shape = canvas_shapes::show(ui, texts, state, panning || is_brushing);
        if let Some(points) = state.points() {
            points_handles::show(ui, texts, state, points.id);
        } else {
            canvas_handles::show(ui, state, panning || is_brushing);
        }
        // After every shape, or the ones on top would cover it.
        if let Some(focused) = shape.or(connector) {
            YuragiFocusRing::show_over_drawing(
                ui,
                &focused,
                YuragiRadius::CONTROL,
                YuragiColors::of(ui.ctx()).background,
            );
        }
        canvas_text::show(ui, texts, state);

        if state.pen().is_some() && !panning {
            pen_canvas::show(ui, texts, state);
        } else if is_brushing && !panning {
            cube_canvas::show(ui, state);
        } else if !panning {
            select_box(ui, background, state);
        }
        guides(ui, state);
        gesture(ui, state);
        // Over the panels too: it comes from one of them.
        new_object(ui.ctx(), state);
        if state.diagram().shapes().is_empty() && state.gesture().is_none() && state.pen().is_none()
        {
            empty(ui, view, texts);
        }
    }
}

/// The menu of the right button, under the pointer.
pub fn open_menu(ui: &Ui, state: &mut EditorState, is_of_selection: bool) {
    if let Some(place) = ui.input(|input| input.pointer.latest_pos()) {
        state.context_menu = Some(ContextMenu { place, is_of_selection });
    }
}

/// The identity of an object for the keyboard and the pointer.
pub fn object_id(id: ObjectId) -> Id {
    Id::unique(("yuragi_object", id.0))
}

/// The place of the pointer in the diagram.
pub fn pointer(ui: &Ui, state: &EditorState) -> Option<Pos2> {
    ui.input(|input| input.pointer.latest_pos()).map(|place| state.camera.to_diagram(place))
}

/// Where the button went down, which is a little before the drag began.
pub fn press(ui: &Ui, state: &EditorState) -> Option<Pos2> {
    ui.input(|input| input.pointer.press_origin()).map(|place| state.camera.to_diagram(place))
}

/// Carries on or ends a drag that began on `response`.
pub fn follow(ui: &Ui, response: &Response, state: &mut EditorState) {
    let Some(place) = pointer(ui, state) else { return };
    let (free, even) = ui.input(|input| (input.modifiers.alt, input.modifiers.shift));
    if response.dragged_by(PointerButton::Primary) {
        state.drag_to(place, free, even);
    }
    if response.drag_stopped_by(PointerButton::Primary) {
        let from = match state.gesture() {
            Some(super::super::super::state::Gesture::Connect { from, .. }) => Some(from.shape),
            _ => None,
        };
        let target = shape_at(state, place).filter(|target| Some(*target) != from);
        state.finish_gesture(place, target);
    }
}

/// The top shape at a point.
pub fn shape_at(state: &EditorState, place: Pos2) -> Option<ObjectId> {
    let mut shapes = state.diagram().shapes().iter().rev();
    shapes.find(|shape| shape.frame.contains(place)).map(|shape| shape.id)
}

/// Wheel, pinch, middle button, or Space and drag. Says if it is panning now.
pub fn navigate(ui: &Ui, view: Rect, state: &mut EditorState) -> bool {
    let place = ui.input(|input| input.pointer.latest_pos()).filter(|place| view.contains(*place));
    let is_ours = place.is_some_and(|place| ui.ctx().layer_id_at(place) == Some(ui.layer_id()));
    let Some(place) = place.filter(|_| is_ours) else { return false };
    let (zoom, scroll) = ui.input(|input| (input.zoom_delta(), input.smooth_scroll_delta()));
    if (zoom - 1.0).abs() > f32::EPSILON {
        state.camera.zoom_by(zoom, place);
    } else {
        state.camera.pan(scroll);
    }
    let is_writing = ui.ctx().text_edit_focused();
    let (space, primary, middle, delta) = ui.input(|input| {
        let pointer = &input.pointer;
        (
            input.key_down(Key::Space) && !is_writing,
            pointer.primary_down(),
            pointer.middle_down(),
            pointer.delta(),
        )
    });
    let panning = state.gesture().is_none() && (middle || (space && primary));
    if panning {
        state.camera.pan(delta);
    }
    if panning || space {
        ui.set_cursor_icon(if panning { CursorIcon::Grabbing } else { CursorIcon::Grab });
    }
    panning
}

fn select_box(ui: &Ui, background: &Response, state: &mut EditorState) {
    let keep = ui.input(|input| input.modifiers.shift);
    if background.clicked() && !keep {
        state.select([]);
    }
    if background.drag_started_by(PointerButton::Primary)
        && let Some(start) = press(ui, state)
    {
        state.start_marquee(start, keep);
    }
    follow(ui, background, state);
}

fn empty(ui: &Ui, view: Rect, texts: &YuragiTexts) {
    let colors = YuragiColors::of(ui.ctx());
    let title = ui.painter().text(
        view.center(),
        Align2::CENTER_BOTTOM,
        texts.editor_empty_title,
        YuragiTypography::TITLE_2.font(),
        colors.text,
    );
    let hint = ui.painter().layout(
        texts.finder_empty(&keys_of_finder(ui.ctx())),
        YuragiTypography::BODY.font(),
        colors.muted,
        view.width() - 2.0 * YuragiCanvas::TEXT_MARGIN,
    );
    let corner = title.center_bottom() + egui::vec2(-hint.size().x / 2.0, YuragiSpacing::GAP_4);
    ui.painter().galley(corner, hint, colors.muted);
}
