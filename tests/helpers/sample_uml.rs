use egui::pos2;
use yuragi::core::theme::YuragiSwatch;
use yuragi::features::editor::{
    Connector, ConnectorLook, EditorState, LineStyle, LineWay, ObjectId, PanelGroup, ShapeKind, Tip,
};

use super::sample_texts::FLOW;
use super::{AppHarness, Scene};

pub fn joined(
    state: &mut EditorState,
    from: ObjectId,
    to: ObjectId,
    look: ConnectorLook,
) -> ObjectId {
    let id = ObjectId::default();
    state.join(Connector { id, from, to, from_pin: None, to_pin: None, look }).unwrap()
}

/// An interface, two classes, two tables, a person and the states of a door.
/// Returns the connector of the inheritance.
pub fn draw_uml(state: &mut EditorState) -> ObjectId {
    let mut add = |kind, words: &str, x, y, swatch| {
        let id = state.add_filled(kind, words.to_owned(), pos2(x, y));
        state.set_swatch(swatch);
        id
    };
    let blue = YuragiSwatch::Blue;
    let paper = YuragiSwatch::Paper;
    let speaks = add(ShapeKind::Class, "«interfaz»\nHabla\n--\n+ saludar()", 100.0, 60.0, blue);
    let person = add(
        ShapeKind::Class,
        "Persona\n--\n+ nombre: Texto\n- edad: Número\n--\n+ saludar()",
        100.0,
        320.0,
        paper,
    );
    let house =
        add(ShapeKind::Class, "Casa\n--\n+ calle: Texto\n--\n+ abrir()", 420.0, 320.0, paper);
    let green = YuragiSwatch::Green;
    let people = add(
        ShapeKind::Table,
        "personas\n--\nid: número (llave)\nnombre: texto",
        740.0,
        60.0,
        green,
    );
    let orders = add(
        ShapeKind::Table,
        "pedidos\n--\nid: número (llave)\npersona: número",
        740.0,
        320.0,
        green,
    );
    let actor = add(ShapeKind::Actor, "Cliente", 420.0, 40.0, paper);
    let buys = add(ShapeKind::Ellipse, "Comprar", 420.0, 180.0, YuragiSwatch::Amber);
    let start = add(ShapeKind::Start, "Llega", 60.0, 520.0, paper);
    let open = add(ShapeKind::Rounded, "Abierta", 260.0, 520.0, YuragiSwatch::Vermilion);
    let closed = add(ShapeKind::Rounded, "Cerrada", 540.0, 520.0, YuragiSwatch::Vermilion);
    let finish = add(ShapeKind::Finish, "Sale", 760.0, 520.0, paper);
    add(ShapeKind::Note, "Ojo: la puerta\nse atora", 960.0, 520.0, YuragiSwatch::Amber);
    add(ShapeKind::Package, "Ventas", 960.0, 60.0, paper);
    add(ShapeKind::Hexagon, "Preparar", 960.0, 320.0, paper);
    let words = |words: &str| ConnectorLook { words: words.to_owned(), ..Default::default() };
    let inherits = joined(
        state,
        person,
        speaks,
        ConnectorLook { end: Some(Tip::Triangle), line: LineStyle::Dashed, ..Default::default() },
    );
    joined(
        state,
        person,
        house,
        ConnectorLook {
            start: Tip::FilledDiamond,
            end: Some(Tip::Open),
            start_words: "1".into(),
            end_words: "0..*".into(),
            words: "vive en".into(),
            ..Default::default()
        },
    );
    joined(
        state,
        people,
        orders,
        ConnectorLook { start: Tip::One, end: Some(Tip::ZeroOrMany), ..words("hace") },
    );
    joined(
        state,
        actor,
        buys,
        ConnectorLook { end: Some(Tip::None), way: LineWay::Straight, ..Default::default() },
    );
    joined(state, start, open, ConnectorLook::default());
    joined(state, open, closed, ConnectorLook { way: LineWay::Curved, ..words("cerrar") });
    joined(state, closed, open, ConnectorLook { way: LineWay::Curved, ..words("abrir") });
    joined(state, closed, closed, words("empujar"));
    joined(state, closed, finish, ConnectorLook { line: LineStyle::Dotted, ..Default::default() });
    inherits
}

impl Scene {
    /// The figures of UML, with a connector selected and their panel.
    pub fn open_uml(self) -> AppHarness {
        let mut harness = self.open_editor();
        let editor = harness.state_mut().editor_mut();
        let inherits = draw_uml(editor);
        editor.panel = PanelGroup::Uml;
        editor.select([inherits]);
        harness.run();
        harness.state_mut().editor_mut().fit_all();
        harness.run();
        harness
    }

    /// The window that draws a text, with a flow in it.
    pub fn open_text(self) -> AppHarness {
        let mut harness = self.open_editor();
        harness.state_mut().editor_mut().open_text(Some(FLOW.to_owned()));
        harness.run();
        harness
    }

    /// The same with something that is not understood.
    pub fn open_wrong_text(self) -> AppHarness {
        let mut harness = self.open_text();
        let open = harness.state_mut().editor_mut().from_text_mut().unwrap();
        open.text.push_str("\n    ¿Y esto?");
        harness.run();
        harness
    }

    /// Several shapes selected, that can be put in order.
    pub fn open_arranged(self) -> AppHarness {
        let mut harness = self.open_text();
        harness.state_mut().editor_mut().use_text(false);
        harness.run();
        harness
    }
}
