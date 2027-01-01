use super::tree::{Expression, Statement, StatementKind as Kind};
use super::writer::{Done, Writer, at};
use super::{CompileProblemKind, functions};

/// The orders of each thing that a program does.
impl Writer {
    pub(super) fn all(&mut self, tree: &[Statement]) -> Done {
        tree.iter().try_for_each(|one| {
            self.line = one.line;
            self.one(&one.kind)
        })
    }

    fn one(&mut self, kind: &Kind) -> Done {
        match kind {
            Kind::Set(name, value) => {
                let cell = self.cell(name)?;
                let value = self.folded(value);
                if let Some(number) = value.known() {
                    return self.order("mov", &[&cell, &number.to_string()], name);
                }
                self.value(&value)?;
                self.order("mov", &[&cell, "a"], name)
            }
            Kind::SetAt(name, place, value) => self.set_at(name, place, value),
            Kind::List(name, values) => {
                let first = self.place(name)?.at;
                for (index, value) in (first..).zip(values) {
                    self.value(value)?;
                    self.order("mov", &[&at(index), "a"], name)?;
                }
                Ok(())
            }
            Kind::Show(value, port) => self.show(value, port.as_ref()),
            Kind::Print(text) => text.chars().try_for_each(|letter| {
                self.order("out", &[&u32::from(letter).to_string()], &letter.to_string())
            }),
            Kind::If(question, yes, no) => {
                let (other, end) = (self.new_label(), self.new_label());
                self.jump(question, &other, false)?;
                self.all(yes)?;
                if !no.is_empty() {
                    self.order("jmp", &[&end], "")?;
                }
                self.label(&other);
                if !no.is_empty() {
                    self.all(no)?;
                    self.label(&end);
                }
                Ok(())
            }
            Kind::While(question, body) => {
                let (start, end) = (self.new_label(), self.new_label());
                self.label(&start);
                self.jump(question, &end, false)?;
                self.repeated(body, &start, &end)
            }
            Kind::Repeat(times, body) => {
                let kept = if self.inside.is_some() { self.counts.pop() } else { None };
                let left = if let Some(kept) = kept { kept } else { self.new_place(None)?.at };
                let (left, start, end) = (at(left), self.new_label(), self.new_label());
                self.value(times)?;
                self.order("mov", &[&left, "a"], "")?;
                self.label(&start);
                self.order("cmp", &[&left, "0"], "")?;
                self.order("jz", &[&end], "")?;
                self.order("dec", &[&left], "")?;
                self.repeated(body, &start, &end)
            }
            // It is written after the program.
            Kind::Function(name, ..) => {
                // Only the ones of the program itself are known.
                if self.inside.is_some() || !self.functions.contains_key(name) {
                    return self.problem(CompileProblemKind::Unexpected(name.clone()));
                }
                Ok(())
            }
            Kind::Return(value) => {
                if self.inside.is_none() {
                    return self
                        .problem(CompileProblemKind::Unexpected(functions::BACK.to_owned()));
                }
                if let Some(value) = value {
                    self.value(value)?;
                }
                self.order("ret", &[], "")
            }
            Kind::Do(value) => self.value(value),
            Kind::Break => match self.loops.last().cloned() {
                Some(end) => self.order("jmp", &[&end], ""),
                None => self.problem(CompileProblemKind::Unexpected(functions::LEAVE.to_owned())),
            },
            Kind::Stop => self.order("hlt", &[], ""),
        }
    }

    fn repeated(&mut self, body: &[Statement], start: &str, end: &str) -> Done {
        self.loops.push(end.to_owned());
        self.all(body)?;
        self.loops.pop();
        self.order("jmp", &[start], "")?;
        self.label(end);
        Ok(())
    }

    fn show(&mut self, value: &Expression, port: Option<&Expression>) -> Done {
        let Some(port) = port.map(|port| self.folded(port)) else {
            self.value(value)?;
            return self.order("out", &["a"], "");
        };
        if let Some(port) = self.simple(&port)? {
            self.value(value)?;
            return self.order("out", &["a", &port], "");
        }
        self.value(value)?;
        self.order("push", &["a"], "")?;
        self.value(&port)?;
        self.order("mov", &["b", "a"], "")?;
        self.order("pop", &["a"], "")?;
        self.order("out", &["a", "b"], "")
    }

    fn set_at(&mut self, name: &str, place: &Expression, value: &Expression) -> Done {
        let place = self.folded(place);
        if let Some(index) = place.known() {
            let cell = at(self.index(name, index)?);
            self.value(value)?;
            return self.order("mov", &[&cell, "a"], name);
        }
        self.value(value)?;
        self.order("push", &["a"], "")?;
        self.address(name, &place)?;
        self.order("mov", &["b", "a"], "")?;
        self.order("pop", &["a"], "")?;
        self.order("mov", &["[b]", "a"], name)
    }
}
