use egui::{
    Context, Frame, Id, Key, Modifiers, Popup, PopupCloseBehavior, RectAlign, ScrollArea, Stroke,
    Ui,
};

use super::super::super::state::{ContextMenu, EditorState};
use super::super::names::action_looks::{action_icon, can_do};
use super::shortcuts::take_copy;
use crate::core::l10n::YuragiTexts;
use crate::core::shortcuts::{YuragiAction, YuragiKeys};
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing,
};
use crate::core::widgets::YuragiMenuRow;
use crate::core::widgets::{YuragiScroll, YuragiScrollEdge};

/// What can be done with what is under the pointer, beside it.
pub struct ContextMenuView;

/// A row, or a line between two groups.
enum Row {
    Do(YuragiAction),
    Cut,
    Copy,
    Paste,
    Apart,
}

impl ContextMenuView {
    /// Opens it without a pointer: under what is selected, or in the middle.
    pub fn open(state: &mut EditorState) {
        let view = state.camera.view();
        let frames = state.selected_shapes().map(|shape| shape.frame);
        let place = frames.reduce(egui::Rect::union).map(|frame| {
            let frame = state.camera.rect_to_screen(frame);
            view.clamp(frame.center_bottom())
        });
        let is_of_selection = !state.selection().is_empty();
        let place = place.unwrap_or_else(|| view.center());
        state.context_menu = Some(ContextMenu { place, is_of_selection });
    }

    pub fn show(ctx: &Context, texts: &YuragiTexts, state: &mut EditorState) {
        let Some(menu) = state.context_menu else { return };
        let colors = YuragiColors::of(ctx);
        let frame = Frame::new()
            .fill(colors.surface)
            .stroke(Stroke::new(YuragiBorders::THIN, colors.border))
            .corner_radius(YuragiRadius::PANEL)
            .inner_margin(YuragiSpacing::GAP_4);
        let room = ctx.content_rect().height() - 2.0 * YuragiSpacing::GAP_32;
        let id = Id::unique("yuragi_context_menu");
        let mut is_open = true;
        let rows = rows(state, menu);
        let layer = egui::LayerId::new(egui::Order::Foreground, id);
        let shown = Popup::new(id, ctx.clone(), menu.place, layer)
            .open_bool(&mut is_open)
            .align(RectAlign::BOTTOM_START)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .width(YuragiSizes::CONTEXT_MENU)
            .frame(frame)
            .show(|ui| {
                YuragiScroll::show_to(
                    YuragiScrollEdge::Both,
                    ScrollArea::vertical(),
                    room,
                    ui,
                    |ui| {
                        // Room for the focus ring, which the edge would cut.
                        let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
                        inset.show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_4;
                            content(ui, texts, state, &rows, id)
                        })
                    },
                )
            });
        // The keyboard went on to something else, which the menu could cover.
        let focused = ctx.memory(egui::Memory::focused).and_then(|id| ctx.read_response(id));
        let was_left = shown.as_ref().is_some_and(|shown| {
            focused.is_some_and(|focused| focused.layer_id != shown.response.layer_id)
        });
        if was_left {
            state.context_menu = None;
            return;
        }
        let is_done = shown.is_some_and(|shown| shown.inner.inner.inner);
        if is_done || !is_open {
            state.context_menu = None;
            // Escape only closes the menu, and nothing under it.
            ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        }
    }
}

fn rows(state: &EditorState, menu: ContextMenu) -> Vec<Row> {
    use YuragiAction as Do;
    if !menu.is_of_selection {
        return vec![
            Row::Do(Do::Find),
            Row::Do(Do::FromText),
            Row::Do(Do::Formula),
            Row::Paste,
            Row::Apart,
            Row::Do(Do::SelectAll),
            Row::Do(Do::Fit),
            Row::Apart,
            Row::Do(Do::Test),
            Row::Do(Do::Export),
            Row::Do(Do::AsText),
            Row::Do(Do::Versions),
        ];
    }
    let shapes = state.selected_shapes().count();
    let mut rows = vec![Row::Cut, Row::Copy, Row::Paste];
    if shapes == 0 {
        // Only a connector.
        rows.extend([Row::Apart, Row::Do(Do::CopyLook)]);
        rows.extend([Row::Do(Do::PasteLook), Row::Do(Do::Delete)]);
        return rows;
    }
    rows.extend([Row::Do(Do::Duplicate), Row::Apart]);
    if shapes == 1 {
        rows.push(Row::Do(Do::Write));
    } else {
        rows.push(Row::Do(Do::Connect));
        rows.push(Row::Do(Do::Group));
    }
    if state.can_ungroup() {
        rows.push(Row::Do(Do::Ungroup));
    }
    rows.extend([
        Row::Do(Do::Front),
        Row::Do(Do::SendBack),
        Row::Do(Do::Lock),
        Row::Apart,
        Row::Do(Do::Blocks),
        Row::Do(Do::Export),
        Row::Apart,
        Row::Do(Do::Delete),
    ]);
    rows
}

/// Says if something was chosen.
fn content(
    ui: &mut Ui,
    texts: &YuragiTexts,
    state: &mut EditorState,
    rows: &[Row],
    id: Id,
) -> bool {
    let ctx = ui.ctx().clone();
    let is_new = ctx.data_mut(|data| {
        let last = data.get_temp_mut_or_default::<Option<egui::Pos2>>(id);
        let place = state.context_menu.map(|menu| menu.place);
        std::mem::replace(last, place) != place
    });
    let mut is_done = false;
    let mut is_first = true;
    let keys = |key| ctx.format_shortcut(&egui::KeyboardShortcut::new(Modifiers::COMMAND, key));
    for row in rows {
        let (label, icon, note, is_enabled) = match row {
            Row::Apart => {
                let color = YuragiColors::of(&ctx).divider;
                let size = egui::vec2(ui.available_width(), YuragiBorders::THIN);
                let (line, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                ui.painter().rect_filled(line, 0.0, color);
                continue;
            }
            Row::Do(action) => {
                let note = YuragiKeys::words(&ctx, &YuragiKeys::now(&ctx, *action));
                // The lock says which of its two things it will do.
                let (label, icon) = match action {
                    YuragiAction::Lock if state.has_locked() => {
                        (texts.layers_let_go_it, YuragiIcons::LOCK_OPEN)
                    }
                    YuragiAction::Lock => (texts.layers_lock_it, YuragiIcons::LOCK),
                    _ => (action.label(texts), action_icon(*action)),
                };
                (label, icon, note, can_do(*action, state))
            }
            Row::Cut => (texts.finder_cut, YuragiIcons::ERASER, keys(Key::X), true),
            Row::Copy => (texts.finder_copy, YuragiIcons::DUPLICATE, keys(Key::C), true),
            Row::Paste => (texts.finder_paste, YuragiIcons::SAVE, keys(Key::V), true),
        };
        let response =
            YuragiMenuRow::new(label).icon(icon).note(&note).enabled(is_enabled).show(ui);
        // The keyboard goes to it, wherever it was opened from.
        if std::mem::take(&mut is_first) && is_new {
            response.request_focus();
        }
        if !response.clicked() {
            continue;
        }
        is_done = true;
        match row {
            Row::Do(action) => YuragiKeys::ask(&ctx, *action),
            Row::Cut => take_copy(&ctx, state, true),
            Row::Copy => take_copy(&ctx, state, false),
            Row::Paste => ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste),
            Row::Apart => {}
        }
    }
    is_done
}
