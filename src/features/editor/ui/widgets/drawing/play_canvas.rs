use std::time::Duration;

use egui::{
    CursorIcon, EventFilter, Key, Modifiers, OpenUrl, Rect, Response, Role, Sense, Ui, UiBuilder,
    WidgetInfo,
};

use super::super::super::super::data::models::{ChipKind, Diagram, Shape, ShapeKind};
use super::super::super::super::data::services::{Devices, Lanes, Player};
use super::super::super::state::{Camera, EditorState, Stage};
use super::super::names::chip_names::spoken_reading;
use super::super::names::editor_names::shape_name;
use super::super::painters::connector_painter::{ConnectorPainter, line_color};
use super::super::painters::cube_painter::CubePainter;
use super::super::painters::fork_painter::ForkPainter;
use super::super::painters::moving_shape::{paint_leaving, paint_moving};
use super::super::painters::part_painter::knob_radius;
use super::super::painters::signal_painter;
use super::super::painters::tech_painter::TechPainter;
use super::canvas::{navigate, object_id};
use super::canvas_overlay::pattern;
use super::device_keys;
use super::in_view::InView;
use super::page_turner::PageTurner;
use super::part_hands::{drag, hold};
use super::show_tools::ShowTools;
use super::story_keys;
use super::used::Used;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiCanvas, YuragiColors, YuragiRadius, YuragiTheme};
use crate::core::widgets::{YuragiFocusRing, YuragiTooltip};

/// The diagram while it is used: its parts answer to who presses them.
pub struct PlayCanvas;

impl PlayCanvas {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
        let view = ui.available_rect_before_wrap();
        state.set_view(view);
        state.go_on(ui.ctx());
        state.stage.shows_away = false;
        if let Some(player) = state.player_mut() {
            player.go_on(ui.input(|input| input.time));
            if let Some(rests) = player.rests() {
                ui.ctx().request_repaint_after(Duration::from_secs_f64(rests));
            }
        }
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(view));
        ui.set_clip_rect(view);
        let ctx = ui.ctx().clone();
        let backdrop = state.diagram().background;
        let used = backdrop.scope(&ctx, || {
            navigate(ui, view, state);
            let camera = PageTurner::show(ui, state);
            state.player().and_then(|player| draw(ui, texts, player, &camera, &state.stage))
        });
        if let Some(Used::Reached(frame)) = used {
            state.camera.glide(|camera| camera.reveal(frame));
        }
        if let (Some(Used::Pressed(id)), Some(player)) = (&used, state.player())
            && let Some(address) = player.diagram().shape(*id).and_then(|shape| shape.address())
        {
            ctx.open_url(OpenUrl::new_tab(address));
        }
        if let (Some(used), Some(player)) = (used, state.player_mut()) {
            used.go(player);
        }
        ShowTools::paint(ui, state);
        state.follow_cues();
    }
}

fn draw(
    ui: &Ui,
    texts: &YuragiTexts,
    player: &Player,
    camera: &Camera,
    stage: &Stage,
) -> Option<Used> {
    let colors = YuragiColors::of(ui.ctx());
    let diagram = player.diagram();
    ui.painter().rect_filled(camera.view(), 0.0, colors.background);
    pattern(ui.painter(), camera, diagram.background.pattern, colors.grid);
    let area = InView::area(camera);
    CubePainter::look(ui.ctx(), diagram);
    TechPainter::set_alive(ui.ctx(), true);
    // The lanes go under everything, also under the lines.
    let lanes = diagram.shapes().iter().filter(|shape| shape.kind.is_lane());
    for shape in lanes.filter(|shape| !player.is_hidden(shape.id) && !player.is_gone(shape.id)) {
        paint_moving(ui.painter(), shape, camera, stage, true);
    }
    connectors(ui, player, diagram, camera, stage, area);
    let mut used = None;
    let mut focused = None;
    for shape in diagram.shapes().iter().filter(|shape| !player.is_gone(shape.id)) {
        let is_hidden = player.is_hidden(shape.id);
        if area.intersects(shape.frame) || !stage.is_empty() {
            if !shape.kind.is_lane() {
                paint_moving(ui.painter(), shape, camera, stage, true);
            }
            if is_hidden {
                continue;
            }
            if stage.moment(shape.id).is_none() {
                let frame = camera.rect_to_screen(stage.frame(shape));
                signal_painter::chip(ui.painter(), player, shape, frame, camera.zoom());
            }
            tell(ui, texts, player, shape, camera);
        }
        if shape.chip.is_some_and(|chip| chip.kind.is_device()) {
            let frame = camera.rect_to_screen(stage.frame(shape));
            let (what, key) = device_keys::show(ui, texts, player, shape, frame, camera.zoom());
            used = used.or(what);
            focused = focused.or(key);
        }
        if shape.story.is_some() {
            let frame = camera.rect_to_screen(stage.frame(shape));
            let (what, key) = story_keys::show(ui, texts, player, shape, frame);
            used = used.or(what);
            focused = focused.or(key);
        }
        if !is_hidden && player.is_usable(shape) {
            let is_movable = player.is_movable(shape.id);
            let frame = camera.rect_to_screen(stage.frame(shape));
            let response = part(ui, texts, shape, frame, is_movable);
            // Where it goes is said before it is pressed.
            let response = match shape.address() {
                Some(address) => YuragiTooltip::show(response, &address),
                None => response,
            };
            if is_movable {
                used = used.or(drag(ui, &response, shape, camera));
            }
            used = used.or(hold(ui, &response, shape, player));
            used = used.or(answer(ui, &response, shape, camera));
            if response.has_focus() {
                focused = Some(response);
            }
        }
    }
    for (shape, pose) in stage.leaving() {
        paint_leaving(ui.painter(), shape, camera, pose);
    }
    if let Some(focused) = focused {
        YuragiFocusRing::show_over_drawing(
            ui,
            &focused,
            YuragiRadius::CONTROL,
            YuragiColors::of(ui.ctx()).background,
        );
    }
    used
}

/// A connector that carries a signal shows it.
fn connectors(
    ui: &Ui,
    player: &Player,
    diagram: &Diagram,
    camera: &Camera,
    stage: &Stage,
    area: Rect,
) {
    let (colors, theme) = (YuragiColors::of(ui.ctx()), YuragiTheme::current(ui.ctx()));
    let mut forks = ForkPainter::default();
    let lanes = Lanes::of(diagram, |shape| stage.seen(shape));
    for one in diagram.connectors() {
        let ends = (diagram.shape(one.from), diagram.shape(one.to));
        let (Some(from), Some(to)) = ends else { continue };
        let is_gone = player.is_gone(one.from) || player.is_gone(one.to);
        if is_gone || !area.intersects(from.frame.union(to.frame)) {
            continue;
        }
        let route = lanes.route(one, (from, stage.seen(from)), (to, stage.seen(to)));
        if let Some((color, words)) =
            signal_painter::line(ui.painter(), camera, player, one, &route)
        {
            if let Some(words) = words {
                forks.tell(one, &route, words, color);
            }
            forks.add(one, &route, color);
            continue;
        }
        let color = if from.is_on() { colors.selection } else { line_color(one, theme) };
        let color = color.gamma_multiply(stage.line_part(one, from, to));
        ConnectorPainter { painter: ui.painter(), camera, color }.show(one, &route);
    }
    forks.paint(ui.painter(), camera);
}

fn part(ui: &Ui, texts: &YuragiTexts, shape: &Shape, frame: Rect, is_movable: bool) -> Response {
    let is_slider = shape.kind == ShapeKind::Slider;
    let sense = if is_slider || is_movable { Sense::click_and_drag() } else { Sense::click() };
    // Apart from the one of the editor, whose answers are others.
    let id = object_id(shape.id).with("play");
    let response = ui.interact(frame, id, sense);
    let name = shape_name(shape, texts);
    response.widget_info(|| match shape.kind {
        ShapeKind::Slider => WidgetInfo::slider(true, f64::from(shape.level), &name),
        ShapeKind::Switch | ShapeKind::Cube => {
            WidgetInfo::selected(Role::Switch, true, shape.is_on(), &name)
        }
        _ => WidgetInfo::labeled(Role::Button, true, &name),
    });
    if response.hovered() {
        ui.set_cursor_icon(CursorIcon::PointingHand);
    }
    response
}

/// Says what a probe or a screen shows to who hears it.
fn tell(ui: &Ui, texts: &YuragiTexts, player: &Player, shape: &Shape, camera: &Camera) {
    let Some(kind) = shape.chip.map(|chip| chip.kind) else { return };
    let words = match kind {
        ChipKind::Probe | ChipKind::Digits | ChipKind::Segments | ChipKind::LedBar => {
            let Some((reading, _)) = player.reading(shape.id, Some(1)) else { return };
            spoken_reading(reading, texts)
        }
        ChipKind::TextScreen => {
            let Some(keep) = player.circuit().and_then(|circuit| circuit.keeps(shape.id)) else {
                return;
            };
            Devices::lines(&keep.cells).join("\n")
        }
        _ => return,
    };
    let sense = Sense::hover();
    let place = camera.rect_to_screen(shape.frame);
    let response = ui.interact(place, object_id(shape.id).with("probe"), sense);
    response.widget_info(|| {
        WidgetInfo::labeled(Role::Label, true, texts.chips_reads(&shape_name(shape, texts), &words))
    });
}

fn answer(ui: &Ui, response: &Response, shape: &Shape, camera: &Camera) -> Option<Used> {
    if response.gained_focus() {
        return Some(Used::Reached(shape.frame));
    }
    if shape.kind != ShapeKind::Slider {
        return response.clicked().then_some(Used::Pressed(shape.id));
    }
    let slid = |level| Some(Used::Slid(shape.id, level));
    if let Some(place) = response.interact_pointer_pos() {
        let frame = camera.rect_to_screen(shape.frame);
        let radius = knob_radius(frame);
        let along = (place.x - frame.left() - radius) / (frame.width() - 2.0 * radius).max(1.0);
        return slid(along.clamp(0.0, 1.0) * Shape::FULL);
    }
    if !response.has_focus() {
        return None;
    }
    let filter = EventFilter { horizontal_arrows: true, ..Default::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
    let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    if pressed(Key::ArrowRight) {
        return slid(shape.level + YuragiCanvas::LEVEL_STEP);
    }
    if pressed(Key::ArrowLeft) {
        return slid(shape.level - YuragiCanvas::LEVEL_STEP);
    }
    None
}
