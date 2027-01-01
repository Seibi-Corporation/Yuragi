use super::super::super::models::{ShiftWay, Signal};
use super::super::arithmetic::Arithmetic;
use super::CompileProblemKind;
use super::tree::{Expression, Operator};
use super::writer::{Done, Writer, at};

/// The orders that leave a number in `a`.
impl Writer {
    pub(super) fn value(&mut self, value: &Expression) -> Done {
        let value = self.folded(value);
        if let Some(simple) = self.simple(&value)? {
            let about = if let Expression::Name(name) = &value { name } else { "" };
            return self.order("mov", &["a", &simple], about);
        }
        match &value {
            Expression::Call(name, with) => self.call(name, with),
            Expression::Read => self.order("in", &["a"], ""),
            Expression::At(name, place) => {
                self.address(name, place)?;
                self.order("mov", &["a", "[a]"], name)
            }
            Expression::Turned(inside) => {
                self.value(inside)?;
                self.order("not", &["a"], "")
            }
            Expression::Negative(inside) => {
                self.value(inside)?;
                self.order("mov", &["b", "a"], "")?;
                self.order("mov", &["a", "0"], "")?;
                self.order("sub", &["a", "b"], "")
            }
            Expression::Both(operator, both) if !operator.is_question() => {
                let [a, b] = self.both(&both[0], &both[1])?;
                self.sum(*operator, &a, &b)
            }
            question => self.answer(question),
        }
    }

    /// Something that an order reads by itself: a number, or a place of memory.
    pub(super) fn simple(
        &self,
        value: &Expression,
    ) -> Result<Option<String>, super::CompileProblem> {
        Ok(match value {
            Expression::Number(number) => Some(number.to_string()),
            Expression::Name(name) => Some(self.cell(name)?),
            Expression::At(name, place) => match place.known() {
                Some(index) => Some(at(self.index(name, index)?)),
                None => None,
            },
            _ => None,
        })
    }

    /// Two numbers ready for an order: the first one is always in `a`.
    pub(super) fn both(
        &mut self,
        one: &Expression,
        two: &Expression,
    ) -> Result<[String; 2], super::CompileProblem> {
        let first = "a".to_owned();
        let two = self.folded(two);
        if let Some(two) = self.simple(&two)? {
            self.value(one)?;
            return Ok([first, two]);
        }
        self.value(one)?;
        self.order("push", &["a"], "")?;
        self.value(&two)?;
        self.order("mov", &["b", "a"], "")?;
        self.order("pop", &["a"], "")?;
        Ok([first, "b".to_owned()])
    }

    fn sum(&mut self, operator: Operator, a: &str, b: &str) -> Done {
        let order = match operator {
            Operator::Add => "add",
            Operator::Sub => "sub",
            Operator::Mul => "mul",
            Operator::Div => "div",
            Operator::BitAnd => "and",
            Operator::BitOr => "or",
            Operator::BitXor => "xor",
            Operator::Left => "shl",
            Operator::Right => "shr",
            _ => {
                // What is left: the number without the times that the other fits.
                self.order("mov", &["c", a], operator.sign())?;
                self.order("div", &["c", b], "")?;
                self.order("mul", &["c", b], "")?;
                return self.order("sub", &[a, "c"], "");
            }
        };
        self.order(order, &[a, b], "")
    }

    /// The place of memory of one of a list, that is always the same.
    pub(super) fn index(&self, name: &str, index: u64) -> Result<u64, super::CompileProblem> {
        let place = self.place(name)?;
        let Some(count) = place.count else {
            return self.problem(CompileProblemKind::Unexpected(name.to_owned()));
        };
        if index >= count {
            return self.problem(CompileProblemKind::OutOfList(name.to_owned()));
        }
        Ok(place.at + index)
    }

    /// The same when it is only known while it works. It stays in `a`.
    pub(super) fn address(&mut self, name: &str, place: &Expression) -> Done {
        let first = self.index(name, 0)?;
        self.value(place)?;
        if first > 0 { self.order("add", &["a", &first.to_string()], name) } else { Ok(()) }
    }

    /// The sums that are always the same are done now, as the processor does them.
    pub(super) fn folded(&self, value: &Expression) -> Expression {
        let mask = Signal::mask(self.bits);
        let number = |number: u64| Expression::Number(number & mask);
        match value {
            Expression::Number(one) => number(*one),
            Expression::Negative(inside) => match self.folded(inside) {
                Expression::Number(one) => number(one.wrapping_neg()),
                other => Expression::Negative(Box::new(other)),
            },
            Expression::Turned(inside) => match self.folded(inside) {
                Expression::Number(one) => number(!one),
                other => Expression::Turned(Box::new(other)),
            },
            Expression::At(name, place) => {
                Expression::At(name.clone(), Box::new(self.folded(place)))
            }
            Expression::Both(operator, both) => {
                let [a, b] = [&both[0], &both[1]].map(|one| self.folded(one));
                let done = a.known().zip(b.known());
                let done = done.and_then(|(a, b)| sum(*operator, a, b, self.bits));
                done.map_or_else(|| Expression::Both(*operator, Box::new([a, b])), number)
            }
            other => other.clone(),
        }
    }
}

/// `None` for what is left to the processor: a question, or nothing to divide by.
fn sum(operator: Operator, a: u64, b: u64, bits: u8) -> Option<u64> {
    Some(match operator {
        Operator::Add => a.wrapping_add(b),
        Operator::Sub => a.wrapping_sub(b),
        Operator::Mul => a.wrapping_mul(b),
        Operator::Div => a.checked_div(b)?,
        Operator::Rest => a.checked_rem(b)?,
        Operator::BitAnd => a & b,
        Operator::BitOr => a | b,
        Operator::BitXor => a ^ b,
        Operator::Left => Arithmetic::shift(ShiftWay::Left, a, b, bits),
        Operator::Right => Arithmetic::shift(ShiftWay::Right, a, b, bits),
        _ => return None,
    })
}
