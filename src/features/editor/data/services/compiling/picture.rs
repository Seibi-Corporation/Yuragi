use egui::{Pos2, Rect, vec2};

use super::super::super::models::{
    Connector, ConnectorLook, Diagram, LineWay, ObjectId, ShapeKind, Tip,
};
use super::super::{Arrange, Toward};
use super::tree::{Expression, Statement, StatementKind as Kind};
use crate::core::theme::{YuragiCanvas, YuragiSizes, YuragiSwatch};

/// The tree of a program as a diagram: each thing over the ones that it needs.
/// `say` is how a word of the language is written.
pub fn draw(tree: &[Statement], say: Say) -> Diagram {
    let mut picture = Picture(Diagram::default(), say);
    let first = picture.add("{ }", YuragiSwatch::Ink, None);
    for statement in tree {
        picture.statement(statement, first);
    }
    let mut diagram = picture.0;
    let ids: Vec<_> = diagram.shapes().iter().map(|shape| shape.id).collect();
    for (id, by) in Arrange::Tree(Toward::Down).moves(&diagram, &ids) {
        if let Some(shape) = diagram.shape_mut(id) {
            shape.translate(by);
        }
    }
    diagram
}

type Say = fn(&'static str) -> &'static str;

struct Picture(Diagram, Say);

impl Picture {
    fn add(&mut self, text: &str, swatch: YuragiSwatch, over: Option<ObjectId>) -> ObjectId {
        let [wide, tall] = YuragiCanvas::NODE;
        let letters = text.chars().map(|_| YuragiSizes::CODE_LETTER).sum::<f32>();
        let size = vec2((letters + YuragiCanvas::GROUP_MARGIN).max(wide * 0.5), tall);
        let frame = Rect::from_min_size(Pos2::ZERO, size);
        let id = self.0.add(ShapeKind::Rounded, frame, swatch);
        if let Some(shape) = self.0.shape_mut(id) {
            text.clone_into(&mut shape.text);
        }
        if let Some(from) = over {
            let look = ConnectorLook {
                end: Some(Tip::None),
                way: LineWay::Curved,
                ..ConnectorLook::default()
            };
            let (new, from_pin, to_pin) = (ObjectId::default(), None, None);
            self.0.join(Connector { id: new, from, to: id, from_pin, to_pin, look });
        }
        id
    }

    fn statement(&mut self, statement: &Statement, over: ObjectId) {
        let (order, say) = (YuragiSwatch::Blue, self.1);
        let (text, values): (String, Vec<&Expression>) = match &statement.kind {
            Kind::Set(name, value) => ([name, " ="].concat(), vec![value]),
            Kind::SetAt(name, place, value) => ([name, "[ ] ="].concat(), vec![place, value]),
            Kind::List(name, values) => ([name, " = [ ]"].concat(), values.iter().collect()),
            Kind::Show(value, port) => {
                (say("show").to_owned(), [value].into_iter().chain(port.as_ref()).collect())
            }
            Kind::Print(text) => ([say("print"), " \u{22}", text, "\u{22}"].concat(), vec![]),
            Kind::If(question, ..) => (say("if").to_owned(), vec![question]),
            Kind::While(question, _) => (say("while").to_owned(), vec![question]),
            Kind::Repeat(times, _) => (say("repeat").to_owned(), vec![times]),
            Kind::Function(name, parts, _) => {
                ([name, "(", &parts.join(", "), ")"].concat(), vec![])
            }
            Kind::Return(value) => (say("return").to_owned(), value.iter().collect()),
            Kind::Do(value) => {
                self.value(value, over);
                return;
            }
            Kind::Break => (say("break").to_owned(), vec![]),
            Kind::Stop => (say("stop").to_owned(), vec![]),
        };
        let own = self.add(&text, order, Some(over));
        for value in values {
            self.value(value, own);
        }
        let parts = statement.inside();
        let has_two = parts.len() > 1;
        for (index, part) in parts.into_iter().enumerate().filter(|(_, part)| !part.is_empty()) {
            // The two parts of an if, apart.
            let sign = if index == 0 { "{ }" } else { self.1("else") };
            let holder = if has_two { self.add(sign, YuragiSwatch::Paper, Some(own)) } else { own };
            part.iter().for_each(|one| self.statement(one, holder));
        }
    }

    fn value(&mut self, value: &Expression, over: ObjectId) {
        let (sum, number, name) = (YuragiSwatch::Amber, YuragiSwatch::Green, YuragiSwatch::Paper);
        match value {
            Expression::Number(one) => {
                self.add(&one.to_string(), number, Some(over));
            }
            Expression::Name(one) => {
                self.add(one, name, Some(over));
            }
            Expression::Read => {
                self.add(self.1("read"), number, Some(over));
            }
            Expression::At(one, place) => {
                let own = self.add(&[one, "[ ]"].concat(), name, Some(over));
                self.value(place, own);
            }
            Expression::Call(one, with) => {
                let own = self.add(&[one, "( )"].concat(), YuragiSwatch::Vermilion, Some(over));
                with.iter().for_each(|one| self.value(one, own));
            }
            Expression::Both(operator, both) => {
                let own = self.add(operator.sign(), sum, Some(over));
                both.iter().for_each(|one| self.value(one, own));
            }
            Expression::Not(inside) | Expression::Negative(inside) | Expression::Turned(inside) => {
                let sign = match value {
                    Expression::Not(_) => "!",
                    Expression::Negative(_) => "-",
                    _ => "~",
                };
                let own = self.add(sign, sum, Some(over));
                self.value(inside, own);
            }
        }
    }
}
