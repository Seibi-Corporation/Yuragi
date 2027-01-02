//! Some code in a figure, next to what it does.

use egui::{pos2, vec2};
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{EditorState, ObjectId, ShapeKind};

use super::{AppHarness, Scene};

pub const CODE: &str = r#"/* Cuenta los pedidos
   de un día. */
fn total(orders: &[Order]) -> u32 {
    let mut sum = 0; // todavía nada
    for order in orders {
        sum += order.pieces;
    }
    println!("{sum} piezas");
    sum
}"#;
const QUERY: &str = "SELECT day, sum(pieces)\nFROM orders -- todos\nWHERE day > '2026';";

pub fn draw_code(state: &mut EditorState) -> [ObjectId; 3] {
    let first = state.add_shape(ShapeKind::Rounded, pos2(-300.0, 0.0));
    state.start_text(first, Some("Pedidos".to_owned()));
    state.finish_text(0.0);
    let code = state.add_shape(ShapeKind::Code, pos2(0.0, 0.0));
    state.start_text(code, Some(CODE.to_owned()));
    state.finish_code(vec2(360.0, 232.0));
    let query = state.add_shape(ShapeKind::Code, pos2(20.0, 300.0));
    state.start_text(query, Some(QUERY.to_owned()));
    state.finish_code(vec2(240.0, 92.0));
    state.set_swatch(YuragiSwatch::Blue);
    state.select([first, code]);
    state.connect_selection();
    state.select([]);
    [first, code, query]
}

impl Scene {
    pub fn open_code(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        draw_code(editor);
        editor.fit_all();
        harness.run();
        harness
    }

    pub fn open_code_writing(self) -> AppHarness {
        let mut harness = self.open_code();
        let editor = harness.state_mut().editor_mut();
        let code = editor.diagram().shapes().iter().find(|one| one.text == CODE).unwrap().id;
        editor.start_text(code, None);
        harness.run();
        harness
    }
}
