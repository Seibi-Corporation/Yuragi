use egui::Ui;

use super::super::super::super::data::models::{ObjectId, Shape, Signal};
use super::super::super::super::data::services::CellsText;
use super::super::super::state::EditorState;
use super::chip_fields::hint;
use crate::core::l10n::YuragiTexts;
use crate::core::theme::{YuragiColors, YuragiTypography};
use crate::core::widgets::{YuragiText, YuragiTextField};

/// What is being written, which may not be a number yet.
#[derive(Debug, Clone, Default)]
struct Draft {
    text: String,
    cells: Vec<u64>,
    wrong: Option<String>,
}

const ROWS: usize = 4;

/// The content of a memory.
pub struct CellsField;

impl CellsField {
    pub fn show(ui: &mut Ui, texts: &YuragiTexts, state: &mut EditorState, shape: &Shape) {
        let Some(chip) = shape.chip else { return };
        let id = Self::id(shape.id);
        let kept: Option<Draft> = ui.data(|data| data.get_temp(id));
        // Undo, or another file, can bring something else.
        let mut draft = kept.filter(|draft| draft.cells == shape.cells).unwrap_or_else(|| Draft {
            text: CellsText::write(&shape.cells),
            cells: shape.cells.clone(),
            wrong: None,
        });
        let field = YuragiTextField::new(texts.chips_cells).rows(ROWS);
        if field.show(ui, &mut draft.text).changed() {
            match CellsText::read(&draft.text, Signal::mask(chip.bits), chip.ways()) {
                Ok(cells) => {
                    draft.wrong = None;
                    draft.cells.clone_from(&cells);
                    state.set_cells(shape.id, cells);
                }
                Err(word) => draft.wrong = Some(word),
            }
        }
        match &draft.wrong {
            Some(word) => {
                let color = YuragiColors::of(ui.ctx()).error.text;
                let words = texts.chips_cells_wrong(word);
                YuragiText::new(&words, YuragiTypography::CAPTION).color(color).show(ui);
            }
            None => hint(ui, texts.chips_cells_hint),
        }
        ui.data_mut(|data| data.insert_temp(id, draft));
    }

    fn id(shape: ObjectId) -> egui::Id {
        egui::Id::unique(("yuragi_cells", shape.0))
    }
}
