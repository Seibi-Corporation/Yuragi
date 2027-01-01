use egui::{
    EventFilter, Frame, Key, Modifiers, PointerButton, Pos2, Rect, Response, Role, Sense, Stroke,
    Ui, UiBuilder, WidgetInfo, vec2,
};

use super::super::super::super::data::models::{Block, BlockKind, Event, ObjectId, Script, Slot};
use super::super::super::state::{BlocksTable, Piece};
use super::super::drawing::canvas::object_id;
use super::super::motion::animation_fields::AnimationAsk;
use super::super::names::block_names::{
    BlockLists, EVENT_SWATCH, block_swatch, event_name, events_of,
};
use super::block_fields::{BlockFields, word};
use super::block_shape::BlockShape;
use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiIcons, YuragiRadius, YuragiSizes, YuragiSpacing,
    YuragiSwatch, YuragiTypography,
};
use crate::core::widgets::{
    YuragiChoice, YuragiFade, YuragiFocusRing, YuragiIconButton, YuragiSelect, YuragiText,
};

/// What a person did with the pieces of a script.
#[derive(Debug, Clone, PartialEq)]
pub enum BlockAsk {
    Choose(ObjectId),
    Change(ObjectId, BlockKind),
    When(ObjectId, Event),
    Remove(ObjectId),
    RemoveScript(ObjectId),
    /// Down, or up.
    Step(ObjectId, bool),
    Copy(ObjectId),
    /// The pointer was this far from its corner.
    Drag(ObjectId, egui::Vec2),
    Animation(ObjectId, AnimationAsk),
}

/// Draws the scripts, and gathers where a piece can go.
pub struct BlockPieces<'a> {
    pub lists: &'a BlockLists<'a>,
    pub table: &'a BlocksTable,
    /// Where the dragged piece would go now.
    pub target: Option<Slot>,
    pub asked: Vec<BlockAsk>,
    /// The piece with the keyboard.
    pub focused: Option<Response>,
    /// Every place, with its corner and its width.
    pub slots: Vec<(Slot, Pos2, f32)>,
}

impl BlockPieces<'_> {
    /// After every piece, or the next one would cover it: they touch.
    pub fn ring(&self, ui: &Ui) {
        if let Some(focused) = &self.focused {
            let surface = YuragiColors::of(ui.ctx()).surface;
            YuragiFocusRing::show_over_drawing(ui, focused, YuragiRadius::CONTROL, surface);
        }
    }

    pub fn script(&mut self, ui: &mut Ui, script: &Script) {
        ui.spacing_mut().item_spacing.y = 0.0;
        let texts = self.lists.texts;
        let name = self.lists.name(script.source).to_owned();
        let label = texts.blocks_piece(event_name(script.when, texts), &name);
        let is_part = self.lists.is_part(script.source);
        let events: Vec<_> = events_of(is_part)
            .map(|value| YuragiChoice { value, label: event_name(value, texts) })
            .collect();
        let (hat, asked) = self.header(ui, script.id, &label, EVENT_SWATCH, None, |ui| {
            word(ui, &texts.blocks_when(&name));
            let select = YuragiSelect::new(texts.editor_when, &events).inline();
            let when = select.show(ui, script.when);
            let remove = YuragiIconButton::new(YuragiIcons::CLOSE, texts.blocks_delete_event);
            let removed = remove.small().show(ui).clicked();
            when.map(|when| BlockAsk::When(script.id, when))
                .or(removed.then_some(BlockAsk::RemoveScript(script.id)))
        });
        self.asked.extend(asked);
        if hat.clicked() || hat.gained_focus() {
            self.asked.push(BlockAsk::Choose(script.id));
        }
        if hat.has_focus() && pressed(ui, Key::Delete) {
            self.asked.push(BlockAsk::RemoveScript(script.id));
        }
        self.list(ui, &script.blocks, (script.id, None), EVENT_SWATCH);
    }

    /// A list of pieces. `above` is the color of the one over it.
    fn list(
        &mut self,
        ui: &mut Ui,
        blocks: &[Block],
        (script, within): (ObjectId, Option<(ObjectId, bool)>),
        mut above: YuragiSwatch,
    ) {
        for index in 0..=blocks.len() {
            self.slot(ui, Slot { script, within, index });
            if let Some(block) = blocks.get(index) {
                self.block(ui, block, script, above);
                above = block_swatch(&block.kind);
            }
        }
    }

    /// A place between two pieces. It opens when a dragged one is near.
    fn slot(&mut self, ui: &mut Ui, slot: Slot) {
        let corner = ui.cursor().min;
        let width = ui.available_width();
        self.slots.push((slot, corner, width));
        let is_open = self.target == Some(slot);
        let id = ui.scope_id().with(("slot", slot.script.0, slot.index));
        let id = id.with(slot.within.map(|(holder, is_other)| (holder.0, is_other)));
        let part = YuragiFade::open(ui.ctx(), id, is_open);
        if part > 0.0 {
            let height = part * YuragiSizes::CONTROL_SMALL;
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            let color = YuragiColors::of(ui.ctx()).selection;
            let stroke = Stroke::new(YuragiBorders::THICK, color);
            BlockShape::target(ui.painter(), rect.left_center(), width, stroke);
        }
    }

    fn block(&mut self, ui: &mut Ui, block: &Block, script: ObjectId, above: YuragiSwatch) {
        let swatch = block_swatch(&block.kind);
        let is_dragged =
            self.table.dragged.as_ref().is_some_and(
                |dragged| matches!(&dragged.piece, Piece::Placed(id) if *id == block.id),
            );
        let holds = block.kind.lists().next().is_some();
        ui.scope(|ui| {
            if is_dragged {
                ui.multiply_opacity(0.5);
            }
            let corner = ui.cursor().min;
            let body = holds.then(|| BlockShape::begin(ui));
            self.sentence(ui, block, swatch);
            BlockShape::joint(ui.painter(), corner, above);
            let Some(body) = body else { return };
            for (part, list) in block.kind.lists().enumerate() {
                if part > 0 {
                    let text = self.lists.texts.blocks_else;
                    let margin = vec2(YuragiSpacing::GAP_8, YuragiSpacing::GAP_4);
                    Frame::new().inner_margin(margin).show(ui, |ui| {
                        YuragiText::new(text, YuragiTypography::LABEL).show(ui);
                    });
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.add_space(YuragiSizes::BLOCK_SIDE);
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        // Something to see, and to aim at, while it is empty.
                        ui.set_min_height(YuragiSizes::CONTROL_SMALL);
                        self.list(ui, list, (script, Some((block.id, part > 0))), swatch);
                    });
                });
            }
            ui.add_space(YuragiSizes::BLOCK_FOOT);
            let rect = Rect::from_min_max(corner, pos_of_end(ui));
            body.end(ui.painter(), rect, swatch, self.table.chosen == Some(block.id));
        });
    }

    fn sentence(&mut self, ui: &mut Ui, block: &Block, swatch: YuragiSwatch) {
        let texts = self.lists.texts;
        let label = self.lists.describe(&block.kind);
        let mut kind = block.kind.clone();
        let lists = self.lists;
        let (piece, asked) = self.header(ui, block.id, &label, swatch, Some(block), |ui| {
            let asked = BlockFields::show(ui, lists, &mut kind);
            let remove = YuragiIconButton::new(YuragiIcons::CLOSE, texts.blocks_delete);
            let removed = remove.small().show(ui).clicked();
            asked
                .map(|asked| BlockAsk::Animation(block.id, asked))
                .or(removed.then_some(BlockAsk::Remove(block.id)))
        });
        if kind != block.kind {
            self.asked.push(BlockAsk::Change(block.id, kind));
        }
        self.asked.extend(asked);
        if piece.clicked() || piece.gained_focus() {
            self.asked.push(BlockAsk::Choose(block.id));
        }
        if piece.drag_started_by(PointerButton::Primary)
            && let Some(pointer) = ui.input(|input| input.pointer.press_origin())
        {
            let grab = pointer - piece.rect.min;
            self.asked.push(BlockAsk::Drag(block.id, grab));
        }
        if piece.has_focus() {
            self.keys(ui, &piece, block.id);
        }
    }

    fn keys(&mut self, ui: &Ui, piece: &Response, id: ObjectId) {
        let filter = EventFilter { vertical_arrows: true, ..Default::default() };
        ui.memory_mut(|memory| memory.set_focus_lock_filter(piece.id, filter));
        if pressed(ui, Key::ArrowDown) {
            self.asked.push(BlockAsk::Step(id, true));
        }
        if pressed(ui, Key::ArrowUp) {
            self.asked.push(BlockAsk::Step(id, false));
        }
        if pressed(ui, Key::Delete) || pressed(ui, Key::Backspace) {
            self.asked.push(BlockAsk::Remove(id));
        }
        if ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::D)) {
            self.asked.push(BlockAsk::Copy(id));
        }
    }

    /// The row of a piece with its fields. It answers to the pointer and to
    /// the keyboard where no field does.
    fn header<R>(
        &mut self,
        ui: &mut Ui,
        id: ObjectId,
        label: &str,
        swatch: YuragiSwatch,
        block: Option<&Block>,
        fields: impl FnOnce(&mut Ui) -> R,
    ) -> (Response, R) {
        let is_chosen = self.table.chosen == Some(id);
        // One that holds others has its brick around all of them.
        let holds = block.is_some_and(|block| block.kind.lists().next().is_some());
        let brick = (!holds).then(|| BlockShape::begin(ui));
        let builder =
            UiBuilder::new().scope_id(object_id(id).with("piece")).sense(Sense::click_and_drag());
        let row = ui.scope_builder(builder, |ui| {
            let margin = vec2(YuragiSpacing::GAP_8, YuragiSizes::BLOCK_MARGIN);
            let content = Frame::new().inner_margin(margin).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(YuragiSpacing::GAP_8, YuragiSpacing::GAP_8);
                ui.spacing_mut().interact_size.y = YuragiSizes::CONTROL_SMALL;
                ui.horizontal_wrapped(fields).inner
            });
            content.inner
        });
        let piece = row.response;
        piece.widget_info(|| WidgetInfo::selected(Role::Button, true, is_chosen, label));
        if let Some(brick) = brick {
            brick.end(ui.painter(), piece.rect, swatch, is_chosen);
        }
        if is_chosen && self.table.is_new {
            piece.scroll_to_me(None);
        }
        if piece.has_focus() {
            self.focused = Some(piece.clone());
        }
        (piece, row.inner)
    }
}

fn pressed(ui: &Ui, key: Key) -> bool {
    ui.input_mut(|input| input.consume_key(Modifiers::NONE, key))
}

/// The lowest and rightmost corner of what was put here.
fn pos_of_end(ui: &Ui) -> Pos2 {
    egui::pos2(ui.max_rect().right(), ui.cursor().top())
}
