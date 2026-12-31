//! Diagrams from the texts of other tools.

use egui::Rect;
use yuragi::features::editor::{
    Connector, Diagram, LineStyle, LineWay, Shape, ShapeKind, TextKind, TextProblem,
    TextProblemKind, Tip,
};

use crate::helpers::sample_texts;

fn read(text: &str) -> Diagram {
    let kind = TextKind::of(text).expect("a known kind");
    kind.read(text).unwrap_or_else(|problem| panic!("{problem:?} in {text}"))
}

fn problem(text: &str) -> TextProblem {
    TextKind::of(text).unwrap().read(text).unwrap_err()
}

fn with<'a>(diagram: &'a Diagram, words: &str) -> &'a Shape {
    let found = diagram.shapes().iter().find(|shape| shape.text.lines().any(|line| line == words));
    found.unwrap_or_else(|| panic!("nothing says {words}: {diagram:?}"))
}

/// The connector between two shapes, by a line of their words.
fn between<'a>(diagram: &'a Diagram, from: &str, to: &str) -> &'a Connector {
    let [a, b] = [from, to].map(|words| with(diagram, words).id);
    let found = diagram.connectors().iter().find(|one| one.from == a && one.to == b);
    found.unwrap_or_else(|| panic!("nothing from {from} to {to}"))
}

/// Things of the same kind of layer never cover each other.
fn is_clear(diagram: &Diagram) {
    let shapes: Vec<_> =
        diagram.shapes().iter().filter(|one| one.kind != ShapeKind::Package).collect();
    for (index, one) in shapes.iter().enumerate() {
        for other in &shapes[index + 1..] {
            let shared: Rect = one.frame.intersect(other.frame);
            let covers = shared.is_positive() && shared.area() > 1.0;
            assert!(!covers, "{} covers {}", one.text, other.text);
        }
    }
}

#[test]
fn each_text_says_what_it_is() {
    for (kind, text) in sample_texts::ALL {
        assert_eq!(TextKind::of(text), Some(kind), "{text}");
        let diagram = read(text);
        assert!(diagram.shapes().len() > 2, "{kind:?}");
        assert!(!diagram.connectors().is_empty(), "{kind:?}");
        if kind != TextKind::Sequence {
            is_clear(&diagram);
        }
    }
    for words in ["", "Hola", "Hola, soy yo\nadiós", "Uno\nDos", "graphite is soft"] {
        assert_eq!(TextKind::of(words), None, "{words}");
    }
    // As people copy it from a page.
    assert_eq!(TextKind::of("```mermaid\ngraph TD\nA-->B\n```"), Some(TextKind::Flow));
}

#[test]
fn a_flow_has_its_figures_and_its_groups() {
    let text = "flowchart LR\n  a([Inicio]) --> b{¿Listo?}\n  b -->|sí| c[(Datos)]\n  b -.->|no| a\n  subgraph Casa\n    c ==> d((Fin))\n  end\n  e & f --- a\n  ñu---él";
    let diagram = read(text);
    assert_eq!(with(&diagram, "¿Listo?").kind, ShapeKind::Diamond);
    assert_eq!(with(&diagram, "Datos").kind, ShapeKind::Cylinder);
    assert_eq!(between(&diagram, "¿Listo?", "Datos").look.words, "sí");
    let back = &between(&diagram, "¿Listo?", "Inicio").look;
    assert_ne!(back.line, LineStyle::Solid);
    assert_eq!(between(&diagram, "e", "Inicio").look.end, Some(Tip::None));
    assert_eq!(between(&diagram, "f", "Inicio").look.end, Some(Tip::None));
    let house = with(&diagram, "Casa").frame;
    for inside in ["Datos", "Fin"] {
        assert!(house.contains_rect(with(&diagram, inside).frame), "{inside}");
    }
    assert!(!house.intersects(with(&diagram, "Inicio").frame));
    assert!(with(&diagram, "Inicio").frame.right() < with(&diagram, "¿Listo?").frame.left());
}

#[test]
fn a_class_has_its_members_and_its_relations() {
    let diagram = read(sample_texts::CLASSES);
    let animal = with(&diagram, "Animal");
    assert_eq!(animal.kind, ShapeKind::Class);
    assert!(
        animal.text.contains("+comer()") || animal.text.contains("+ comer()"),
        "{}",
        animal.text
    );
    let relation = diagram
        .connectors()
        .iter()
        .find(|one| one.look.start == Tip::Triangle || one.look.end == Some(Tip::Triangle));
    assert!(relation.is_some());
    // The general one is above.
    assert!(animal.frame.bottom() < with(&diagram, "Perro").frame.top());
}

#[test]
fn a_sequence_goes_down_message_by_message() {
    let diagram = read(sample_texts::SEQUENCE);
    let places: Vec<_> = diagram
        .connectors()
        .iter()
        .map(|one| {
            let line = diagram.shape(one.from).unwrap();
            assert_eq!(line.kind, ShapeKind::Lifeline);
            let pin = line.pins.iter().find(|pin| Some(pin.id) == one.from_pin).unwrap();
            pin.place(line.frame).y
        })
        .collect();
    assert!(places.is_sorted() && places.len() > 3, "{places:?}");
    assert!(places.windows(2).all(|pair| pair[1] - pair[0] > 20.0), "{places:?}");
    // A message to another one is straight.
    let one = &diagram.connectors()[0];
    let y = |id, pin| {
        let line = diagram.shape(id).unwrap();
        line.pins.iter().find(|one| Some(one.id) == pin).unwrap().place(line.frame).y
    };
    assert!((y(one.from, one.from_pin) - y(one.to, one.to_pin)).abs() < 0.1);
    assert_eq!(with(&diagram, "Ana").kind, ShapeKind::Actor);
    let part = diagram.shapes().iter().find(|shape| shape.kind == ShapeKind::Package).unwrap();
    assert!(part.text.starts_with("alt"));
}

#[test]
fn states_have_their_start_and_their_end() {
    let diagram = read(sample_texts::STATES);
    let count = |kind| diagram.shapes().iter().filter(|shape| shape.kind == kind).count();
    assert_eq!((count(ShapeKind::Start), count(ShapeKind::Finish)), (2, 1));
    assert_eq!(between(&diagram, "Cerrada", "Abierta").look.words, "empujar");
    // The name of a group is the group, also before it opens.
    let alarm = diagram.shapes().iter().filter(|shape| shape.text == "Alarma");
    assert_eq!(alarm.map(|shape| shape.kind).collect::<Vec<_>>(), [ShapeKind::Package]);
    between(&diagram, "Abierta", "Alarma");
}

#[test]
fn tables_know_how_many_of_each_there_are() {
    let diagram = read(sample_texts::ENTITIES);
    let look = &between(&diagram, "CLIENTE", "PEDIDO").look;
    assert_eq!((look.start, look.end), (Tip::One, Some(Tip::ZeroOrMany)));
    assert!(with(&diagram, "PEDIDO").text.contains("numero: int (PK)"));

    let diagram = read(sample_texts::SQL);
    let orders = with(&diagram, "pedidos");
    assert!(orders.text.contains("id: integer (pk)"), "{}", orders.text);
    assert!(orders.text.contains("total: decimal(10,2)"), "{}", orders.text);
    assert!(orders.text.contains("cliente: integer (fk)"), "{}", orders.text);
    let look = &between(&diagram, "pedidos", "clientes").look;
    assert_eq!((look.start, look.end), (Tip::ZeroOrMany, Some(Tip::One)));
    between(&diagram, "renglones", "pedidos");
}

#[test]
fn plant_texts_are_of_any_kind() {
    let states = read("@startuml\n[*] -down-> Abierta\nAbierta --> [*] : cerrar\n@enduml");
    assert!(states.shapes().iter().any(|shape| shape.kind == ShapeKind::Start));
    let classes = read(
        "@startuml\nclass Casa {\n  +calle: Texto\n}\ninterface Lugar\nLugar <|.[#red]. Casa\n@enduml",
    );
    assert_eq!(with(&classes, "Casa").kind, ShapeKind::Class);
    assert_eq!(classes.connectors().len(), 1);
    let uses = read(
        "@startuml\nactor Cliente\nrectangle Tienda {\n  (Comprar)\n  (Pagar)\n}\nCliente -> (Comprar)\n(Comprar) ..> (Pagar) : incluye\n@enduml",
    );
    assert_eq!(with(&uses, "Cliente").kind, ShapeKind::Actor);
    assert_eq!(with(&uses, "Comprar").kind, ShapeKind::Ellipse);
    assert!(with(&uses, "Tienda").frame.contains_rect(with(&uses, "Pagar").frame));
    let talk = read("@startuml\nAna -> Luis : hola\nLuis --> Ana : adiós\n@enduml");
    assert_eq!(talk.shapes().iter().filter(|shape| shape.kind == ShapeKind::Lifeline).count(), 2);
    let steps = read(sample_texts::STEPS);
    assert_eq!(with(&steps, "¿Llueve?").kind, ShapeKind::Diamond);
    assert_eq!(between(&steps, "¿Llueve?", "Llevar paraguas").look.words, "sí");
    between(&steps, "Llevar paraguas", "Salir");
    between(&steps, "Llevar lentes", "Salir");
}

#[test]
fn a_list_is_a_tree_with_colors() {
    let diagram = read(sample_texts::LIST);
    let (root, first) = (with(&diagram, "Yuragi"), with(&diagram, "Dibujar"));
    assert!(root.frame.right() < first.frame.left());
    let second = with(&diagram, "Animar");
    assert_ne!(first.swatch, second.swatch);
    assert_eq!(with(&diagram, "Formas").swatch, first.swatch);
    assert_eq!(between(&diagram, "Dibujar", "Formas").look.way, LineWay::Curved);
    let titles = read("# Casa\n## Sala\n- Mesa\n- Silla\n## Cocina\n1. Horno");
    between(&titles, "Casa", "Cocina");
    between(&titles, "Cocina", "Horno");
}

#[test]
fn a_sheet_is_who_goes_to_whom_or_who_is_the_boss() {
    let diagram = read("De;A;Texto\nAna;Luis;hola\nLuis;\"Eva; la otra\";");
    assert_eq!(between(&diagram, "Ana", "Luis").look.words, "hola");
    between(&diagram, "Luis", "Eva; la otra");
    let diagram = read(sample_texts::SHEET);
    assert!(with(&diagram, "Eva").text.contains("Directora"));
    between(&diagram, "Eva", "Luis");
    // Any other table, when a person says that it is one.
    let cards = TextKind::Sheet.read("nombre,edad\nAna,3\nEva,4").unwrap();
    assert_eq!(with(&cards, "Ana").text, "Ana\n--\nedad: 3");
}

#[test]
fn a_problem_says_its_line() {
    let line = |text: &str| (problem(text).line, problem(text).kind);
    assert_eq!(line("graph TD\nsubgraph Uno\nA-->B").1, TextProblemKind::NotClosed);
    assert_eq!(line("erDiagram\nA {\nint b").0, 2);
    assert_eq!(line("stateDiagram-v2\nA --> B\nqué es esto").0, 3);
    assert_eq!(line("create table a (id int"), (1, TextProblemKind::NotClosed));
    assert_eq!(line("graph TD"), (1, TextProblemKind::Empty));
    let many: String = (0..2100).map(|one| format!("- {one}\n")).collect();
    assert_eq!(line(&many).1, TextProblemKind::TooMany);
}

#[test]
fn no_text_breaks_anything() {
    // Every beginning of every sample, with the kind of all of them.
    for (_, text) in sample_texts::ALL {
        let ends = text.char_indices().map(|(end, _)| end).step_by(7);
        for end in ends {
            for kind in TextKind::ALL {
                let _ = kind.read(&text[..end]);
            }
        }
    }
    for odd in [
        "-->",
        "A -->",
        "{",
        "}",
        "end",
        "(((",
        "\"",
        "[*]",
        "a:::b",
        "ñ-ñ->ñ",
        "note",
        ":",
        "|||",
        "create table",
        "ANOTE İ",
        "İbreaK K",
        "if",
        "İİK->ñ",
    ] {
        for (_, text) in sample_texts::ALL {
            let first = text.lines().next().unwrap();
            for kind in TextKind::ALL {
                let _ = kind.read(&format!("{first}\n{odd}\n{odd} {odd}"));
            }
        }
    }
}
