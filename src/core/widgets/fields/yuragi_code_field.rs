use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{
    Context, Id, Margin, Rect, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, vec2,
};

use crate::core::theme::{
    YuragiBorders, YuragiColors, YuragiRadius, YuragiSizes, YuragiSpacing, YuragiTypography,
};
use crate::core::widgets::interaction::YuragiFocusRing;
use crate::core::widgets::layout::YuragiScroll;
use crate::core::widgets::text::YuragiText;

/// A long text with its name above. It never gets taller than its room: what
/// does not fit goes along inside.
#[must_use]
pub struct YuragiCodeField<'a> {
    label: &'a str,
    height: f32,
    takes_focus: bool,
}

impl<'a> YuragiCodeField<'a> {
    pub const fn new(label: &'a str, height: f32) -> Self {
        Self { label, height, takes_focus: false }
    }

    /// The keyboard goes to it while it `is_new`, which ends when it is there:
    /// the first picture of a window only measures it, and would lose the focus.
    pub fn focus_while(mut self, ctx: &Context, is_new: &mut bool) -> Self {
        *is_new &= !ctx.memory(|memory| memory.has_focus(field_id(self.label)));
        self.takes_focus = *is_new;
        self
    }

    /// Says if the person changed it.
    pub fn show(self, ui: &mut Ui, text: &mut String) -> bool {
        let colors = YuragiColors::of(ui.ctx());
        YuragiText::new(self.label, YuragiTypography::CAPTION).color(colors.muted).show(ui);
        let height = self.height.max(YuragiSizes::CONTROL);
        let size = vec2(ui.available_width(), height);
        let (place, _) = ui.allocate_exact_size(size, Sense::hover());
        let line = Stroke::new(YuragiBorders::THIN, colors.border);
        let fill = colors.surface;
        ui.painter().rect(place, YuragiRadius::CONTROL, fill, line, StrokeKind::Inside);
        let inside = place.shrink(YuragiSpacing::GAP_4);
        let mut inner = ui.new_child(UiBuilder::new().id_salt(self.label).max_rect(inside));
        let scroll = ScrollArea::vertical().auto_shrink(false).max_height(inside.height());
        let response = YuragiScroll::show(scroll, &mut inner, |ui| {
            let margin = Margin::from(vec2(YuragiSpacing::GAP_8, YuragiSpacing::GAP_4));
            let rows = (inside.height() / YuragiTypography::BODY.line).floor();
            let field = TextEdit::multiline(text)
                .id(field_id(self.label))
                .frame(egui::Frame::NONE.inner_margin(margin))
                .text_color(colors.text)
                .desired_rows((rows as usize).saturating_sub(1))
                .desired_width(f32::INFINITY);
            ui.add(field)
        });
        let mut response = response.inner;
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_label(self.label);
            node.set_bounds(bounds(place));
        });
        if self.takes_focus {
            response.request_focus();
        }
        let changed = response.changed();
        // Around all of it, and not around the lines that are out of view.
        response.rect = place;
        response.interact_rect = place;
        YuragiFocusRing::show(ui, &response, YuragiRadius::CONTROL);
        changed
    }
}

impl YuragiCodeField<'_> {
    /// Writes `piece` where the cursor of the field called `label` is, which
    /// gets the keyboard. What was selected goes in the first braces of the
    /// piece, and the next ones are selected, to write over them.
    pub fn insert(ctx: &Context, label: &str, text: &mut String, piece: &str) {
        let id = field_id(label);
        let mut state = TextEditState::load(ctx, id).unwrap_or_default();
        let count = text.chars().count();
        let range = state.cursor.char_range().map(|range| range.as_sorted_char_range());
        let range = range.map_or(count..count, |range| {
            usize::from(range.start).min(count)..usize::from(range.end).min(count)
        });
        let byte = |index: usize| text.char_indices().nth(index).map_or(text.len(), |(at, _)| at);
        let bytes = byte(range.start)..byte(range.end);
        let chosen = text[bytes.clone()].to_owned();
        let piece = match hole(piece, 0) {
            Some(first) if !chosen.is_empty() => {
                [&piece[..first.start], &chosen, &piece[first.end..]].concat()
            }
            _ => piece.to_owned(),
        };
        let from = hole(&piece, 0)
            .map_or(0, |first| if chosen.is_empty() { first.start } else { first.end });
        let next = hole(&piece, from.saturating_sub(1)).filter(|_| piece.contains('{'));
        let chosen = next.unwrap_or(piece.len()..piece.len());
        let place = |at: usize| CCursor::new(range.start + piece[..at].chars().count());
        let chosen = CCursorRange::two(place(chosen.start), place(chosen.end));
        text.replace_range(bytes, &piece);
        state.cursor.set_char_range(Some(chosen));
        state.store(ctx, id);
        ctx.memory_mut(|memory| memory.request_focus(id));
    }
}

/// What is inside of the first braces that open after a place.
fn hole(piece: &str, after: usize) -> Option<std::ops::Range<usize>> {
    let start = after + piece.get(after..)?.find('{')? + 1;
    Some(start..start + piece.get(start..)?.find('}')?)
}

fn field_id(label: &str) -> Id {
    Id::unique(("yuragi_code_field", label))
}

/// Where it is for who hears the screen.
fn bounds(place: Rect) -> egui::accesskit::Rect {
    egui::accesskit::Rect {
        x0: place.min.x.into(),
        y0: place.min.y.into(),
        x1: place.max.x.into(),
        y1: place.max.y.into(),
    }
}
