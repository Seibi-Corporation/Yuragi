use egui::{Align, Frame, LayerId, Layout, Order, Rect, ScrollArea, Ui, UiBuilder, vec2};

use super::super::super::super::data::models::{Noise, ObjectId, ReadyNoise, Script, Slot};
use super::super::super::state::{CurveTarget, Dragged, EditorState, LibraryState, Piece};
use super::super::fields::link_fields::page_ways;
use super::super::motion::animation_fields::{AnimationAsk, move_choices};
use super::super::names::block_names::{
    BlockLists, BlockObject, EVENT_SWATCH, block_swatch, event_name,
};
use super::super::names::editor_names::{short_name, state_names};
use super::block_palette::{BlockPalette, Taken};
use super::block_pieces::{BlockAsk, BlockPieces};
use super::block_shape::BlockShape;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiIcons, YuragiSizes, YuragiSpacing, YuragiTypography};
use crate::core::widgets::YuragiScroll;
use crate::core::widgets::{YuragiChoice, YuragiIconButton, YuragiText};

/// The table where the pieces are put together. It takes the place of the
/// panel of the selection.
pub struct BlocksPanel;

impl BlocksPanel {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, library: &LibraryState) {
        header(ui, texts, state);
        let muted = YuragiColors::of(ui.ctx()).muted;
        let Some(source) = state.single_shape().map(|shape| shape.id) else {
            YuragiText::body(texts.blocks_nothing).color(muted).show(ui);
            state.blocks_mut().dragged = None;
            return;
        };
        YuragiText::new(texts.blocks_hint, YuragiTypography::CAPTION).color(muted).show(ui);
        ui.add_space(YuragiSpacing::GAP_4);

        // Copies, because the pieces change the diagram while they are used.
        let diagram = state.diagram().clone();
        let shapes = diagram.shapes().iter();
        let objects: Vec<_> = shapes
            .map(|shape| BlockObject {
                id: shape.id,
                name: short_name(shape, texts),
                is_part: shape.kind.is_part(),
                states: state_names(&diagram, &diagram.group_of(shape.id), texts),
            })
            .collect();
        let moves = move_choices(texts, &diagram, library.animations());
        let curves = library.curves();
        let ready = ReadyNoise::ALL
            .map(|kind| YuragiChoice { value: Noise::Ready(kind), label: kind.name(texts) });
        let own = diagram.noises().iter();
        let own =
            own.map(|(id, one)| YuragiChoice { value: Noise::Own(*id), label: one.name.as_str() });
        let noises: Vec<_> = own.chain(ready).collect();
        let scripts: Vec<_> = diagram.scripts_of(source).collect();
        let ways = page_ways(&diagram, texts, state.link_of(source));
        let pages: Vec<_> =
            ways.iter().map(|(value, label)| YuragiChoice { value: *value, label }).collect();
        let (objects, moves, noises, pages) = (&objects, &moves, &noises, &pages);
        let lists = BlockLists { texts, objects, curves, moves, noises, pages };

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = YuragiSpacing::GAP_8;
            let taken = ui
                .vertical(|ui| {
                    ui.set_width(YuragiSizes::BLOCK_PALETTE);
                    palette(ui, &lists, source)
                })
                .inner;
            match taken {
                Some(Taken::Added(piece)) => state.place(source, piece, None),
                Some(Taken::Dragged(piece, grab)) => {
                    state.blocks_mut().dragged = Some(Dragged { piece, grab });
                }
                None => {}
            }
            ui.vertical(|ui| table(ui, state, library, &lists, source, &scripts));
        });
    }
}

fn header(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState) {
    ui.horizontal(|ui| {
        YuragiText::new(texts.blocks_title, YuragiTypography::TITLE_3).show(ui);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if YuragiIconButton::new(YuragiIcons::CLOSE, texts.blocks_close).show(ui).clicked() {
                state.toggle_blocks();
            }
        });
    });
}

fn palette(ui: &mut Ui, lists: &BlockLists<'_>, source: ObjectId) -> Option<Taken> {
    let scroll = ScrollArea::vertical().id_salt("palette").auto_shrink(false);
    let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
    let content = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.y = YuragiSpacing::GAP_8;
        BlockPalette::show(ui, lists, source)
    };
    YuragiScroll::show(scroll, ui, |ui| inset.show(ui, content).inner).inner
}

/// The scripts of the object, and the piece that is over them.
fn table(
    ui: &mut Ui,
    state: &mut EditorState,
    library: &LibraryState,
    lists: &BlockLists<'_>,
    source: ObjectId,
    scripts: &[&Script],
) {
    let area = ui.available_rect_before_wrap();
    let target_id = ui.scope_id().with("target");
    let target: Option<Slot> = ui.data(|data| data.get_temp(target_id)).flatten();
    let table = state.blocks().clone();
    let mut pieces = BlockPieces {
        lists,
        table: &table,
        target,
        asked: Vec::new(),
        focused: None,
        slots: Vec::new(),
    };
    let scroll = ScrollArea::vertical().id_salt("scripts").auto_shrink(false);
    let inset = Frame::new().inner_margin(YuragiSpacing::GAP_4);
    let content = |ui: &mut Ui| {
        for script in scripts {
            ui.push_id(script.id.0, |ui| pieces.script(ui, script));
            ui.add_space(YuragiSpacing::GAP_16);
        }
        pieces.ring(ui);
        if scripts.is_empty() {
            let muted = YuragiColors::of(ui.ctx()).muted;
            YuragiText::body(lists.texts.blocks_empty).color(muted).show(ui);
        }
    };
    YuragiScroll::show(scroll, ui, |ui| inset.show(ui, content));
    let BlockPieces { asked, slots, .. } = pieces;

    state.blocks_mut().is_new = false;
    let target = match &table.dragged {
        Some(dragged) => drag(ui, state, lists, source, dragged, &slots, area),
        None => None,
    };
    ui.data_mut(|data| data.insert_temp(target_id, target));
    for one in asked {
        answer(state, library, lists.texts, one);
    }
}

/// Follows a piece in the air. Gives back where it would go.
fn drag(
    ui: &Ui,
    state: &mut EditorState,
    lists: &BlockLists<'_>,
    source: ObjectId,
    dragged: &Dragged,
    slots: &[(Slot, egui::Pos2, f32)],
    area: Rect,
) -> Option<Slot> {
    let pointer = ui.input(|input| input.pointer.latest_pos())?;
    let corner = pointer - dragged.grab;
    let is_inside = area.contains(pointer);
    let is_event = matches!(dragged.piece, Piece::Event(_));
    // Up and down says where, and the side says inside of which one.
    let far = |place: egui::Pos2| {
        let away = place - corner;
        away.y.abs() + away.x.abs() / 2.0
    };
    let near = slots.iter().filter(|_| is_inside && !is_event);
    let near = near.map(|(slot, place, _)| (far(*place), *slot));
    let near = near.min_by(|one, other| one.0.total_cmp(&other.0));
    let target = near.filter(|(far, _)| *far < YuragiSizes::BLOCK_REACH).map(|(_, slot)| slot);

    if ui.input(|input| input.pointer.any_down()) {
        ghost(ui, state, lists, dragged, corner);
        ui.ctx().request_repaint();
        return target;
    }
    let is_released = ui.input(|input| input.pointer.any_released());
    state.blocks_mut().dragged = None;
    if !is_released {
        return None;
    }
    let is_new = !matches!(dragged.piece, Piece::Placed(_));
    match (&dragged.piece, target) {
        (Piece::Placed(id), None) if !ui.max_rect().contains(pointer) => state.remove_block(*id),
        // In an empty place of the table it goes at the end.
        (piece, target) if is_inside && (is_new || target.is_some()) => {
            state.place(source, piece.clone(), target);
        }
        _ => {}
    }
    None
}

/// The piece in the hand, over everything.
fn ghost(
    ui: &Ui,
    state: &EditorState,
    lists: &BlockLists<'_>,
    dragged: &Dragged,
    corner: egui::Pos2,
) {
    let (text, swatch) = match &dragged.piece {
        Piece::Event(event) => (event_name(*event, lists.texts).to_owned(), EVENT_SWATCH),
        Piece::New(kind) => (lists.describe(kind), block_swatch(kind)),
        Piece::Placed(id) => {
            let Some(block) = state.diagram().block(*id) else { return };
            (lists.describe(&block.kind), block_swatch(&block.kind))
        }
    };
    let layer = LayerId::new(Order::Tooltip, egui::Id::unique("yuragi_dragged_piece"));
    let size = vec2(YuragiSizes::BLOCK_PALETTE + YuragiSizes::BLOCK_NUMBER, YuragiSizes::CONTROL);
    let rect = Rect::from_min_size(corner, size);
    let mut top =
        Ui::new(ui.ctx().clone(), layer.id, UiBuilder::new().layer_id(layer).max_rect(rect));
    let brick = BlockShape::begin(&top);
    brick.end(top.painter(), rect, swatch, true);
    top.scope_builder(UiBuilder::new().max_rect(rect.shrink(YuragiSpacing::GAP_8)), |ui| {
        YuragiText::new(&text, YuragiTypography::LABEL).truncated().show(ui);
    });
}

fn answer(state: &mut EditorState, library: &LibraryState, texts: &YuragiTexts, asked: BlockAsk) {
    match asked {
        BlockAsk::Choose(id) => state.blocks_mut().chosen = Some(id),
        BlockAsk::Change(id, kind) => state.set_block(id, kind),
        BlockAsk::When(id, when) => state.set_event(id, when),
        BlockAsk::Remove(id) => state.remove_block(id),
        BlockAsk::RemoveScript(id) => state.remove_script(id),
        BlockAsk::Step(id, is_down) => state.step_block(id, is_down),
        BlockAsk::Copy(id) => state.copy_block(id),
        BlockAsk::Drag(id, grab) => {
            state.blocks_mut().dragged = Some(Dragged { piece: Piece::Placed(id), grab });
        }
        BlockAsk::Animation(id, asked) => {
            let target = CurveTarget::Block(id);
            match asked {
                AnimationAsk::Curve(curve) => state.edit_curve(target, curve),
                AnimationAsk::Steps => state.edit_animation(Some(target), texts),
                AnimationAsk::Hear(noise, volume) => state.hear(noise, volume),
                AnimationAsk::Bring => state.room.want_for(id),
                AnimationAsk::Use(index) => {
                    if let Some(own) = library.animations().get(index) {
                        state.use_animation(target, own, None);
                    }
                }
            }
        }
    }
}
