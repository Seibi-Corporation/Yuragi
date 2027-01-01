use super::CompileProblemKind;
use super::tree::{Expression, Statement, StatementKind};
use super::writer::{Done, Writer, at};

pub(super) const BACK: &str = "return";
pub(super) const LEAVE: &str = "break";

/// The label of a function, that is never the one of something else.
fn label(name: &str) -> String {
    ["f_", name].concat()
}

/// The functions, and calling them.
impl Writer {
    pub(super) fn all_functions(&mut self, tree: &[Statement]) -> Done {
        for statement in tree {
            let StatementKind::Function(name, _, body) = &statement.kind else { continue };
            self.line = statement.line;
            self.inside = Some(name.clone());
            self.label(&label(name));
            // The ones that count for it are known before any of its calls.
            self.keep_counts(name, body)?;
            self.all(body)?;
            self.order("mov", &["a", "0"], "")?;
            self.order("ret", &[], "")?;
        }
        self.inside = None;
        Ok(())
    }

    fn keep_counts(&mut self, name: &str, body: &[Statement]) -> Done {
        self.counts.clear();
        for _ in 0..repeats(body) {
            let place = self.new_place(None)?.at;
            self.counts.push(place);
            if let Some(function) = self.functions.get_mut(name) {
                function.kept.push(place);
            }
        }
        Ok(())
    }

    /// Calls a function. What it gives back stays in `a`. One that calls itself
    /// would lose its own numbers, so they wait in the stack.
    pub(super) fn call(&mut self, name: &str, with: &[Expression]) -> Done {
        let Some(function) = self.functions.get(name).cloned() else {
            return self.problem(CompileProblemKind::UnknownName(name.to_owned()));
        };
        if function.parts.len() != with.len() {
            return self.problem(CompileProblemKind::WrongCount(name.to_owned()));
        }
        let inside = self.inside.as_ref().and_then(|inside| self.functions.get(inside));
        let kept: Vec<_> = inside
            .map(|inside| inside.kept.iter().map(|one| at(*one)).collect())
            .unwrap_or_default();
        for cell in &kept {
            self.order("push", &[cell], "")?;
        }
        for value in with {
            self.value(value)?;
            self.order("push", &["a"], "")?;
        }
        for part in function.parts.iter().rev() {
            let Some(place) = function.names.get(part) else { continue };
            self.order("pop", &[&at(place.at)], part)?;
        }
        self.order("call", &[&label(name)], "")?;
        for cell in kept.iter().rev() {
            self.order("pop", &[cell], "")?;
        }
        Ok(())
    }
}

fn repeats(tree: &[Statement]) -> usize {
    let own = |one: &Statement| usize::from(matches!(one.kind, StatementKind::Repeat(..)));
    let inside = |one: &Statement| one.inside().into_iter().map(repeats).sum::<usize>();
    tree.iter().map(|one| own(one) + inside(one)).sum()
}
