use egui::{
    Context, CursorIcon, EventFilter, Key, Modifiers, Rect, Role, Sense, Ui, Vec2, WidgetInfo,
    pos2, vec2,
};

use super::super::super::super::data::models::{DeskPlace, PanelKind};
use super::super::super::state::DeskState;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::{
    YuragiButton, YuragiButtonVariant, YuragiChoice, YuragiChoiceGroup, YuragiFade,
    YuragiFocusRing, YuragiMenu, YuragiNumberField, YuragiText, YuragiTooltip,
};

/// What takes a panel: it is pulled to any side, and a click says where it can
/// go.
pub struct PanelGrip;

pub const fn panel_name<'a>(kind: PanelKind, texts: &YuragiTexts) -> &'a str {
    match kind {
        PanelKind::Shapes => texts.desk_shapes,
        PanelKind::Selection => texts.desk_selection,
        PanelKind::Blocks => texts.desk_blocks,
        PanelKind::Film => texts.desk_film,
        PanelKind::Layers => texts.layers_title,
    }
}

impl PanelGrip {
    /// Says if the panel has to close. `size` is how large it is now.
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        desk: &mut DeskState,
        kind: PanelKind,
        size: f32,
    ) -> bool {
        let inset = YuragiSpacing::GAP_4;
        // Over a part of the margin: what the panel has is worth more.
        let corner = ui.cursor().min - vec2(0.0, inset / 2.0);
        let place = Rect::from_min_size(corner, vec2(ui.available_width(), YuragiSizes::GRIP));
        // Room under it for its focus ring.
        let below = YuragiBorders::FOCUS_OUTSET + 1.0 - ui.spacing().item_spacing.y;
        ui.advance_cursor_after_rect(place.with_max_y(place.bottom() + below));
        let id = ui.scope_id().with(("yuragi_grip", kind));
        let place = place.shrink2(vec2(inset, 0.0));
        let response = ui.interact(place, id, Sense::click_and_drag());
        let label = texts.desk_move(panel_name(kind, texts));
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
        let colors = YuragiColors::of(ui.ctx());
        let fill = YuragiFade::color(&response, colors.surface, colors.hover, colors.pressed);
        ui.painter().rect_filled(place, YuragiRadius::CONTROL, fill);
        dots(ui, place);
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
        let is_loose = desk.spot(kind).place == DeskPlace::Loose;
        if response.drag_started()
            && let Some(pointer) = ui.input(|input| input.pointer.press_origin())
        {
            desk.take(kind, pointer - ui.max_rect().min);
        }
        if response.drag_stopped() {
            // Escape also ends it, and then nothing moves.
            let is_cancelled = ui.input(|input| input.key_pressed(Key::Escape));
            match ui.ctx().pointer_latest_pos().filter(|_| !is_cancelled) {
                Some(pointer) => desk.leave(pointer),
                None => desk.cancel(),
            }
        }
        let mut closes = false;
        YuragiMenu::show(&response, |ui| closes = menu(ui, texts, desk, kind, size));
        if closes {
            YuragiMenu::close(&response);
        }
        let response = response.on_hover_cursor(CursorIcon::Grab);
        let response = YuragiTooltip::show(response, &label);
        // After the tooltip, that would leave the arrows for the next control.
        if response.has_focus() && is_loose {
            let by = arrows(ui.ctx(), response.id);
            if by != Vec2::ZERO {
                desk.put_loose(kind, desk.loose_frame(kind).translate(by));
            }
        }
        closes
    }
}

/// Two lines of points, as something rough to hold.
fn dots(ui: &Ui, place: Rect) {
    let color = YuragiColors::of(ui.ctx()).muted;
    let gap = YuragiSizes::GRIP_DOTS;
    for column in [-2.0_f32, -1.0, 0.0, 1.0, 2.0] {
        for row in [-0.5_f32, 0.5] {
            let center = place.center() + vec2(column, row) * gap;
            ui.painter().circle_filled(center, 1.0, color);
        }
    }
}

fn menu(
    ui: &mut Ui,
    texts: &YuragiTexts,
    desk: &mut DeskState,
    kind: PanelKind,
    size: f32,
) -> bool {
    let spot = desk.spot(kind);
    YuragiText::new(panel_name(kind, texts), YuragiTypography::TITLE_3).show(ui);
    ui.add_space(YuragiSpacing::GAP_4);
    let places = DeskPlace::ALL.map(|value| {
        let label = match value {
            DeskPlace::Left => texts.desk_left,
            DeskPlace::Right => texts.desk_right,
            DeskPlace::Bottom => texts.desk_bottom,
            DeskPlace::Loose => texts.desk_loose,
        };
        YuragiChoice { value, label }
    });
    if let Some(place) = YuragiChoiceGroup::new(texts.desk_place, &places).show(ui, spot.place) {
        if place == DeskPlace::Loose {
            desk.put_loose(kind, desk.loose_frame(kind));
        } else {
            desk.put(kind, place);
        }
    }
    ui.add_space(YuragiSpacing::GAP_8);
    let wide = (ui.available_width() - YuragiSpacing::GAP_8) / 2.0;
    if spot.place == DeskPlace::Loose {
        let mut frame = desk.loose_frame(kind);
        let was = frame;
        ui.horizontal(|ui| {
            let mut size = frame.size();
            YuragiNumberField::new(texts.editor_width, wide).show(ui, &mut size.x);
            YuragiNumberField::new(texts.editor_height, wide).show(ui, &mut size.y);
            frame.max = frame.min + size;
        });
        if frame != was {
            desk.put_loose(kind, frame);
        }
    } else {
        let is_low = spot.place == DeskPlace::Bottom;
        let label = if is_low { texts.editor_height } else { texts.editor_width };
        let mut now = size;
        YuragiNumberField::new(label, wide).show(ui, &mut now);
        if (now - size).abs() > 0.5 {
            desk.resize(kind, now);
        }
    }
    ui.add_space(YuragiSpacing::GAP_8);
    YuragiButton::new(texts.desk_hide, YuragiButtonVariant::Secondary).show(ui).clicked()
}

/// A loose panel goes where the arrows say.
fn arrows(ctx: &Context, id: egui::Id) -> Vec2 {
    // Escape takes away the name of the grip, and the keyboard stays on it.
    let filter = EventFilter {
        horizontal_arrows: true,
        vertical_arrows: true,
        escape: true,
        ..EventFilter::default()
    };
    ctx.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
    let ways = [
        (Key::ArrowDown, Vec2::DOWN),
        (Key::ArrowUp, Vec2::UP),
        (Key::ArrowRight, Vec2::RIGHT),
        (Key::ArrowLeft, Vec2::LEFT),
    ];
    ctx.input_mut(|input| {
        let pressed = ways.iter().filter(|(key, _)| input.consume_key(Modifiers::NONE, *key));
        pressed.fold(Vec2::ZERO, |sum, (_, way)| sum + *way) * YuragiSizes::VIEW_STEP
    })
}

/// A strip at the edge of a panel that makes it larger. Who does not use a
/// mouse has the menu of the grip.
pub fn edge(ui: &Ui, place: DeskPlace, panel: Rect, kind: PanelKind, desk: &mut DeskState) {
    let thick = YuragiSizes::GRIP_EDGE;
    let (strip, cursor) = match place {
        DeskPlace::Left => (panel.with_min_x(panel.right() - thick), CursorIcon::ResizeHorizontal),
        DeskPlace::Right => (panel.with_max_x(panel.left() + thick), CursorIcon::ResizeHorizontal),
        DeskPlace::Bottom => (panel.with_max_y(panel.top() + thick), CursorIcon::ResizeVertical),
        DeskPlace::Loose => (
            Rect::from_min_max(panel.max - Vec2::splat(YuragiSizes::GRIP), panel.max),
            CursorIcon::ResizeNwSe,
        ),
    };
    let id = ui.scope_id().with(("yuragi_edge", kind));
    let response = ui.interact(strip, id, Sense::DRAG).on_hover_cursor(cursor);
    let colors = YuragiColors::of(ui.ctx());
    if place == DeskPlace::Loose {
        let corner = panel.max - Vec2::splat(YuragiSpacing::GAP_4);
        for far in [YuragiSpacing::GAP_4, YuragiSpacing::GAP_8] {
            let line = [pos2(corner.x - far, corner.y), pos2(corner.x, corner.y - far)];
            ui.painter().line_segment(line, egui::Stroke::new(1.0, colors.muted));
        }
    } else if response.hovered() || response.dragged() {
        ui.painter().rect_filled(strip, 0.0, colors.selection);
    }
    let Some(pointer) = response.interact_pointer_pos().filter(|_| response.dragged()) else {
        return;
    };
    match place {
        DeskPlace::Left => desk.resize(kind, pointer.x - panel.left()),
        DeskPlace::Right => desk.resize(kind, panel.right() - pointer.x),
        DeskPlace::Bottom => desk.resize(kind, panel.bottom() - pointer.y),
        DeskPlace::Loose => {
            let size =
                (pointer - panel.min).max(vec2(YuragiSizes::SHAPES_PANEL, YuragiSizes::DESK_LOW));
            desk.put_loose(kind, Rect::from_min_size(panel.min, size));
        }
    }
}
