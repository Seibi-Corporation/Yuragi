use egui::{Rect, Sense, Ui, Vec2, vec2};

use super::super::super::super::data::models::Widget;
use super::super::super::state::{LibraryPage, LibraryState};
use super::big_card::BigCard;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::YuragiSpacing;

/// The widgets as large cards. When some leave, the others glide to their new
/// places.
pub struct LibraryGrid;

impl LibraryGrid {
    /// The one that the person opened.
    pub fn show(
        ui: &mut Ui,
        texts: &YuragiTexts,
        page: &mut LibraryPage,
        library: &LibraryState,
        shown: &[usize],
    ) -> Option<usize> {
        page.go_on(ui.ctx(), shown);
        let gap = YuragiSpacing::GAP_16;
        let width = ui.available_width();
        let (columns, size) = BigCard::columns(width);
        let rows = shown.len().div_ceil(usize::from(columns));
        let rows: f32 = (0..rows).map(|_| size.y + gap).sum();
        let (area, _) = ui.allocate_exact_size(vec2(width, rows), Sense::hover());
        let corner = area.min;
        let mut opened = None;
        let mut goal = Vec2::ZERO;
        let mut column = 0;
        for index in shown {
            let Some(widget) = library.widgets().get(*index) else { continue };
            let place = page.place(ui.ctx(), *index, goal.to_pos2());
            let now = Rect::from_min_size(corner + place.to_vec2(), size);
            let response = ui.interact(
                Rect::from_min_size(corner + goal, size),
                egui::Id::unique(("yuragi_card", *index)),
                Sense::click(),
            );
            let about = about(widget, texts);
            let label = texts.library_open_named(&widget.name, &about);
            let card = BigCard {
                name: &widget.name,
                about: &about,
                label: &label,
                content: &widget.content,
            };
            if card.show(ui, &response, now) {
                opened = Some(*index);
            }
            column += 1;
            goal.x += size.x + gap;
            if column == columns {
                column = 0;
                goal = vec2(0.0, goal.y + size.y + gap);
            }
        }
        opened
    }
}

/// Its group, how many shapes it has, and if it moves.
fn about(widget: &Widget, texts: &YuragiTexts) -> String {
    let count = widget.content.shapes().len();
    let mut about = if count == 1 {
        texts.library_one_shape.to_owned()
    } else {
        texts.library_shapes(&count.to_string())
    };
    if widget.is_alive() {
        about = texts.library_alive(&about);
    }
    about
}
